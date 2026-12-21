export const normalizeProvider = item => {
  if (!item || typeof item !== 'object' || !item.id) return null
  const agent = item.agent === 'claude' ? 'claude' : 'codex'
  return { ...item, agent, config: typeof item.config === 'string' ? item.config : '', command: item.command || agent, enabled: item.enabled !== false }
}

export const chatHistoryKey = (projectId, providerId) => `${projectId}:${providerId}`

export const addProject = (projects, project) => [...projects, project]

export const findProvider = (providers, providerId) => providers.find(provider => provider.id === providerId) || providers[0]

export const readChatHistory = (chats, projectId, providerId, agent) => {
  const history = chats?.[chatHistoryKey(projectId, providerId)]
  if (Array.isArray(history)) return history
  const legacy = chats?.[projectId]
  return agent === 'codex' && Array.isArray(legacy) ? legacy : []
}

export const writeChatHistory = (chats, projectId, providerId, messages) => ({
  ...chats,
  [chatHistoryKey(projectId, providerId)]: messages,
})

export const reorderProviders = (providers, index, delta) => {
  const nextIndex = index + delta
  if (index < 0 || index >= providers.length || nextIndex < 0 || nextIndex >= providers.length) return providers
  const next = [...providers]
  ;[next[index], next[nextIndex]] = [next[nextIndex], next[index]]
  return next
}
