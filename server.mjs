import { createServer } from 'node:http'
import { spawn } from 'node:child_process'
import { stat } from 'node:fs/promises'
import { homedir } from 'node:os'
import path from 'node:path'

const port = Number(process.env.SWITCHBOARD_PORT || 4317)
const allowedOrigins = new Set(['http://localhost:5173', 'http://127.0.0.1:5173'])
const home = homedir()

function configPath(value) {
  const expanded = value.replace(/^~(?=$|[\\/])/, home).replace(/%USERPROFILE%/gi, home).replace(/\$HOME/gi, home)
  return path.resolve(expanded)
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
function runCodex({ provider, projectPath, prompt, providerHome }) {
  return new Promise((resolve, reject) => {
    const args = ['exec', '--json', '--sandbox', 'workspace-write', '--cd', projectPath, prompt]
    const env = { ...process.env, CODEX_HOME: providerHome }
    const child = spawn(provider.command || 'codex', args, { cwd: projectPath, env, shell: false, windowsHide: true })
    let stdout = ''
    let stderr = ''
    const timeout = setTimeout(() => child.kill(), 300_000)
    child.stdout.setEncoding('utf8').on('data', chunk => { stdout += chunk; if (stdout.length > 5_000_000) child.kill() })
    child.stderr.setEncoding('utf8').on('data', chunk => { stderr += chunk.slice(0, 10_000) })
    child.on('error', error => { clearTimeout(timeout); reject(new Error(`Không chạy được ${provider.command || 'codex'}: ${error.message}`)) })
    child.on('close', code => {
      clearTimeout(timeout)
      const events = stdout.split(/\r?\n/).filter(Boolean).flatMap(line => { try { return [JSON.parse(line)] } catch { return [] } })
      const answer = events.filter(event => event.type === 'item.completed' && event.item?.type === 'agent_message').at(-1)?.item?.text
      if (code === 0 && answer) resolve(answer)
      else reject(new Error((stderr.trim() || `Codex ended with exit code ${code ?? 'unknown'}`).slice(-1200)))
    })
  })
}

const server = createServer(async (req, res) => {
  const origin = req.headers.origin
  if (origin && !allowedOrigins.has(origin)) return reply(res, 403, { error: 'Origin is not allowed' })
  if (req.method === 'GET' && req.url === '/api/health') return reply(res, 200, { ok: true })
  if (req.method !== 'POST' || req.url !== '/api/chat') return reply(res, 404, { error: 'Not found' })
  try {
    const body = await readBody(req)
    if (typeof body.projectPath !== 'string' || typeof body.prompt !== 'string' || !body.prompt.trim()) return reply(res, 400, { error: 'Project path and prompt are required' })
    const projectPath = path.resolve(body.projectPath)
    const projectStat = await stat(projectPath).catch(() => null)
    if (!projectStat?.isDirectory()) return reply(res, 400, { error: 'Project folder does not exist' })
    const providers = Array.isArray(body.providers) ? body.providers.filter(provider => provider.enabled && typeof provider.config === 'string' && provider.config.trim()).slice(0, 12) : []
    if (!providers.length) return reply(res, 400, { error: 'No enabled Codex profile is configured' })
    const start = Math.max(0, providers.findIndex(provider => provider.id === body.activeProviderId))
    const ordered = [...providers.slice(start), ...providers.slice(0, start)]
    const history = Array.isArray(body.history) ? body.history.slice(-10) : []
    const transcript = history.map(message => `${message.role === 'assistant' ? 'Assistant' : 'User'}: ${String(message.text).slice(0, 3000)}`).join('\n\n').slice(-24_000)
    const prompt = `${transcript ? `Conversation so far:\n${transcript}\n\n` : ''}User: ${body.prompt.trim().slice(0, 5000)}`
    const failures = []
    for (const provider of ordered) {
      const providerHome = configPath(provider.config)
      const configStat = await stat(providerHome).catch(() => null)
      if (!configStat?.isDirectory()) { failures.push(`${provider.name}: config folder not found`); continue }
      try {
        const answer = await runCodex({ provider, projectPath, prompt, providerHome })
        return reply(res, 200, { answer, providerId: provider.id, providerName: provider.name, fallback: provider.id !== body.activeProviderId, tried: failures.length + 1 })
      } catch (error) { failures.push(`${provider.name}: ${error.message}`) }
    }
    return reply(res, 502, { error: 'Tất cả provider khả dụng đều thất bại.', details: failures })
  } catch (error) {
    return reply(res, 400, { error: error.message || 'Invalid request' })
  }
})

server.listen(port, '127.0.0.1', () => console.log(`Switchboard local service listening at http://127.0.0.1:${port}`))
