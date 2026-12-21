import { createServer } from 'node:http'
import { spawn } from 'node:child_process'
import { mkdir, readFile, stat, writeFile } from 'node:fs/promises'
import { homedir } from 'node:os'
import path from 'node:path'

const port = Number(process.env.SWITCHBOARD_PORT || 4317)
const allowedOrigins = new Set(['http://localhost:5173', 'http://127.0.0.1:5173'])
const home = homedir()
const sessionFile = path.join(home, '.multiai', 'project-sessions.json')
const progressTemplate = `# MultiAI project progress

## Goal
Describe the project goal here.

## Current status
- Not started.

## Completed
- Nothing recorded yet.

## In progress
- Nothing currently in progress.

## Next steps
- Review the project and define the next task.

## Decisions and constraints
- Record important technical decisions and user requirements.

## Validation
- Record relevant checks and their results.
`

function configPath(value) {
  const expanded = value.replace(/^~(?=$|[\\/])/, home).replace(/%USERPROFILE%/gi, home).replace(/\$HOME/gi, home)
  return path.resolve(expanded)
}
function sessionKey(projectPath, providerId) {
  const normalized = process.platform === 'win32' ? projectPath.toLowerCase() : projectPath
  return `${normalized}\n${providerId}`
}
function reply(res, status, body) {
  res.writeHead(status, { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store' })
  res.end(JSON.stringify(body))
}
function readBody(req) {
  return new Promise((resolve, reject) => {
    let text = ''
    req.on('data', chunk => {
      text += chunk
      if (text.length > 2_000_000) { reject(new Error('Request is too large')); req.destroy() }
    })
    req.on('end', () => { try { resolve(JSON.parse(text)) } catch { reject(new Error('Invalid JSON request')) } })
    req.on('error', reject)
  })
}
async function ensureProgressFile(projectPath) {
  const progressPath = path.join(projectPath, 'MULTIAI.md')
  try { await writeFile(progressPath, progressTemplate, { flag: 'wx' }) }
  catch (error) { if (error.code !== 'EEXIST') throw error }
  return readFile(progressPath, 'utf8')
}
async function readSessions() {
  try { return JSON.parse(await readFile(sessionFile, 'utf8')) }
  catch (error) { if (error.code === 'ENOENT') return {}; throw error }
}
async function writeSessions(sessions) {
  await mkdir(path.dirname(sessionFile), { recursive: true })
  await writeFile(sessionFile, JSON.stringify(sessions, null, 2), 'utf8')
}
function runCodex({ provider, projectPath, prompt, providerHome, sessionId }) {
  return new Promise((resolve, reject) => {
    const args = sessionId
      ? ['exec', 'resume', sessionId, '--json', '-']
      : ['exec', '--json', '--sandbox', 'workspace-write', '--cd', projectPath, '-']
    const env = { ...process.env, CODEX_HOME: providerHome }
    const child = spawn(provider.command || 'codex', args, { cwd: projectPath, env, shell: false, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] })
    let stdout = ''
    let stderr = ''
    let oversized = false
    const timeout = setTimeout(() => child.kill(), 300_000)
    child.stdout.setEncoding('utf8').on('data', chunk => {
      stdout += chunk
      if (stdout.length > 5_000_000) { oversized = true; child.kill() }
    })
    child.stderr.setEncoding('utf8').on('data', chunk => { stderr += chunk.slice(0, 10_000) })
    child.on('error', error => { clearTimeout(timeout); reject(new Error(`Không chạy được ${provider.command || 'codex'}: ${error.message}`)) })
    child.on('close', code => {
      clearTimeout(timeout)
      if (oversized) return reject(new Error('Codex trả về quá nhiều dữ liệu'))
      const events = stdout.split(/\r?\n/).filter(Boolean).flatMap(line => { try { return [JSON.parse(line)] } catch { return [] } })
      const answer = events.filter(event => event.type === 'item.completed' && event.item?.type === 'agent_message').at(-1)?.item?.text
      const threadId = events.find(event => event.type === 'thread.started')?.thread_id || sessionId
      if (code === 0 && answer && threadId) resolve({ answer, sessionId: threadId })
      else reject(new Error((stderr.trim() || `Codex ended with exit code ${code ?? 'unknown'}`).slice(-1200)))
    })
    child.stdin.end(prompt)
  })
}

const server = createServer(async (req, res) => {
  const origin = req.headers.origin
  if (origin && !allowedOrigins.has(origin)) return reply(res, 403, { error: 'Origin is not allowed' })
  if (req.method === 'GET' && req.url === '/api/health') return reply(res, 200, { ok: true })
  if (req.method !== 'POST' || !['/api/chat', '/api/session/reset'].includes(req.url)) return reply(res, 404, { error: 'Not found' })
  try {
    const body = await readBody(req)
    if (typeof body.projectPath !== 'string') return reply(res, 400, { error: 'Project path is required' })
    const projectPath = path.resolve(body.projectPath)
    const projectStat = await stat(projectPath).catch(() => null)
    if (!projectStat?.isDirectory()) return reply(res, 400, { error: 'Project folder does not exist' })
    if (req.url === '/api/session/reset') {
      const sessions = await readSessions()
      const prefix = `${process.platform === 'win32' ? projectPath.toLowerCase() : projectPath}\n`
      for (const key of Object.keys(sessions)) if (key.startsWith(prefix)) delete sessions[key]
      await writeSessions(sessions)
      return reply(res, 200, { ok: true })
    }
    if (typeof body.prompt !== 'string' || !body.prompt.trim()) return reply(res, 400, { error: 'Prompt is required' })
    if (Array.isArray(body.providers) && body.providers.some(provider => provider.id === body.activeProviderId && provider.agent === 'claude')) {
      return reply(res, 501, { error: 'Claude Code sessions are available in the native MultiAI desktop app only.' })
    }
    const providers = Array.isArray(body.providers) ? body.providers.filter(provider => provider.enabled && typeof provider.config === 'string' && provider.config.trim()).slice(0, 12) : []
    if (!providers.length) return reply(res, 400, { error: 'No enabled Codex profile is configured' })
    const progress = (await ensureProgressFile(projectPath)).slice(-6000)
    const prompt = `Project checkpoint from MULTIAI.md (keep this file concise and update its completed, in-progress, next steps, and decisions sections after meaningful project work):\n${progress}\n\nCurrent user request:\n${body.prompt.trim().slice(0, 5000)}`
    const sessions = await readSessions()
    const start = Math.max(0, providers.findIndex(provider => provider.id === body.activeProviderId))
    const ordered = [...providers.slice(start), ...providers.slice(0, start)]
    const failures = []
    for (const provider of ordered) {
      const providerHome = configPath(provider.config)
      const configStat = await stat(providerHome).catch(() => null)
      if (!configStat?.isDirectory()) { failures.push(`${provider.name}: config folder not found`); continue }
      const key = sessionKey(projectPath, provider.id)
      const previousSession = sessions[key]
      try {
        const result = await runCodex({ provider, projectPath, prompt, providerHome, sessionId: previousSession })
        const sessionResumed = Boolean(previousSession && previousSession === result.sessionId)
        sessions[key] = result.sessionId
        let sessionWarning = previousSession && !sessionResumed ? 'Codex started a new session; project context was recovered from MULTIAI.md.' : undefined
        try { await writeSessions(sessions) }
        catch (error) { sessionWarning = `Could not persist Codex session: ${error.message}` }
        return reply(res, 200, {
          answer: result.answer,
          providerId: provider.id,
          providerName: provider.name,
          fallback: provider.id !== body.activeProviderId,
          tried: failures.length + 1,
          sessionResumed,
          sessionWarning,
        })
      } catch (error) { failures.push(`${provider.name}: ${error.message}`) }
    }
    return reply(res, 502, { error: 'Tất cả provider khả dụng đều thất bại.', details: failures })
  } catch (error) {
    return reply(res, 400, { error: error.message || 'Invalid request' })
  }
})

server.listen(port, '127.0.0.1', () => console.log(`Switchboard local service listening at http://127.0.0.1:${port}`))
