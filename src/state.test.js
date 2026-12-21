import test from 'node:test'
import assert from 'node:assert/strict'
import { addProject, chatHistoryKey, findProvider, normalizeProvider, readChatHistory, reorderProviders, writeChatHistory } from './state.js'

test('legacy provider profiles migrate to Codex without losing fields', () => {
  const profile = normalizeProvider({ id: 'legacy', name: 'Existing profile', config: 'C:/profiles/old', enabled: true, custom: 7 })
  assert.deepEqual(profile, { id: 'legacy', name: 'Existing profile', config: 'C:/profiles/old', enabled: true, custom: 7, agent: 'codex', command: 'codex' })
})

test('Claude profile keeps its agent and optional config', () => {
  assert.deepEqual(normalizeProvider({ id: 'claude', agent: 'claude', enabled: false }), { id: 'claude', agent: 'claude', enabled: false, config: '', command: 'claude' })
})

test('project and profile histories remain isolated across writes', () => {
  const chats = writeChatHistory({}, 'project-a', 'codex-a', [{ role: 'user', text: 'one' }])
  const next = writeChatHistory(chats, 'project-a', 'claude-a', [{ role: 'user', text: 'two' }])
  assert.equal(chatHistoryKey('project-a', 'codex-a'), 'project-a:codex-a')
  assert.equal(readChatHistory(next, 'project-a', 'codex-a', 'codex')[0].text, 'one')
  assert.equal(readChatHistory(next, 'project-a', 'claude-a', 'claude')[0].text, 'two')
  assert.deepEqual(readChatHistory(next, 'project-b', 'codex-a', 'codex'), [])
})

test('legacy project chat history remains readable for Codex only', () => {
  const chats = { 'project-a': [{ role: 'assistant', text: 'legacy' }] }
  assert.equal(readChatHistory(chats, 'project-a', 'codex-a', 'codex')[0].text, 'legacy')
  assert.deepEqual(readChatHistory(chats, 'project-a', 'claude-a', 'claude'), [])
})

test('provider priority reorder returns a copied array and ignores invalid moves', () => {
  const providers = [{ id: 'a' }, { id: 'b' }]
  const next = reorderProviders(providers, 1, -1)
  assert.deepEqual(next.map(item => item.id), ['b', 'a'])
  assert.notEqual(next, providers)
  assert.equal(reorderProviders(providers, 0, -1), providers)
})

test('project creation preserves existing projects and adds the selected path', () => {
  const existing = [{ id: 'old', path: 'C:/old' }]
  const next = addProject(existing, { id: 'new', path: 'D:/new' })
  assert.deepEqual(existing, [{ id: 'old', path: 'C:/old' }])
  assert.deepEqual(next.map(project => project.path), ['C:/old', 'D:/new'])
})

test('agent selection returns the requested profile and has a safe fallback', () => {
  const profiles = [normalizeProvider({ id: 'codex', agent: 'codex' }), normalizeProvider({ id: 'claude', agent: 'claude' })]
  assert.equal(findProvider(profiles, 'claude').agent, 'claude')
  assert.equal(findProvider(profiles, 'missing').id, 'codex')
})
