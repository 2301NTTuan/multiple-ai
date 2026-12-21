import { useEffect, useState } from 'react'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { ArrowDown, ArrowRight, ArrowUp, Check, ChevronDown, CircleHelp, FileCode2, Folder, FolderOpen, GitBranch, Layers3, MoreHorizontal, PanelLeftClose, Plus, Search, Send, Settings2, ShieldCheck, Sparkles, SquarePen, X } from 'lucide-react'
import { addProject as appendProject, findProvider, normalizeProvider, readChatHistory, reorderProviders, writeChatHistory } from './state.js'
import './App.css'

const demoProjects = [
  { id: 'workspace', name: 'Open a project', path: '', color: '#8b7cf6' },
]
const demoProviders = [
  { id: 'codex-openai', name: 'Codex · OpenAI', vendor: 'Codex CLI', model: 'Codex', config: '~/.codex-openai', state: 'ready', color: '#70d8ad', enabled: true },
  { id: 'codex-business', name: 'Codex · Business', vendor: 'Codex CLI', model: 'Codex', config: '~/.codex-business', state: 'ready', color: '#70d8ad', enabled: true },
  { id: 'codex-xingchi', name: 'Codex · Xingchi', vendor: 'Codex CLI', model: 'Codex', config: '~/.codex-xingchi', state: 'ready', color: '#70d8ad', enabled: true },
  { id: 'codex-openminds', name: 'Codex · OpenMinds', vendor: 'Codex CLI', model: 'Codex', config: '~/.codex-openminds', state: 'ready', color: '#70d8ad', enabled: true },
]
const load = (key, fallback) => { try { return JSON.parse(localStorage.getItem(`switchboard-${key}`)) ?? fallback } catch { return fallback } }
const statusLabel = (status, desktop) => !desktop ? 'Desktop app required' : !status ? 'Checking CLI' : !status.installed ? 'CLI not installed' : status.authenticated === true ? 'CLI ready · signed in' : status.authenticated === false ? 'CLI installed · sign-in required' : 'CLI installed · auth unknown'
const loadProviders = () => {
  const stored = load('providers', [])
  const saved = Array.isArray(stored) ? stored.filter(item => item && typeof item === 'object') : []
  const savedById = new Map(saved.map(item => [item.id, item]))
  if (!savedById.has('codex-business') && savedById.has('codex-work')) savedById.set('codex-business', savedById.get('codex-work'))
  const validIds = new Set(demoProviders.map(item => item.id))
  const legacyProfiles = saved.some(item => ['codex-main', 'codex-work', 'claude', 'gemini'].includes(item.id))
  const savedOrder = saved.map(item => item.id === 'codex-work' ? 'codex-business' : item.id).filter(id => validIds.has(id))
  const order = legacyProfiles ? demoProviders.map(item => item.id) : [...savedOrder, ...demoProviders.map(item => item.id)]
  const builtIns = [...new Set(order)].map(id => {
    const defaults = demoProviders.find(item => item.id === id)
    const previous = savedById.get(id)
    return { ...defaults, enabled: previous?.enabled ?? true, command: previous?.command || 'codex', agent: previous?.agent || 'codex' }
  })
  const custom = saved.filter(item => item.id && !validIds.has(item.id)).map(normalizeProvider).filter(Boolean)
  return [...builtIns, ...custom]
}

export default function App() {
  const [projects, setProjects] = useState(() => load('projects', demoProjects))
  const [providers, setProviders] = useState(loadProviders)
  const [activeProject, setActiveProject] = useState(() => load('active-project', 'multiple-ai'))
  const [activeProvider, setActiveProvider] = useState(() => {
    const saved = load('active-provider', 'codex-openai')
    const migrated = saved === 'codex-main' ? 'codex-openai' : saved === 'codex-work' ? 'codex-business' : saved
    return demoProviders.some(item => item.id === migrated) ? migrated : 'codex-openai'
  })
  const [chats, setChats] = useState(() => load('messages', {}))
  const [draft, setDraft] = useState('')
  const [pending, setPending] = useState(false)
  const [runningTask, setRunningTask] = useState('')
  const [query, setQuery] = useState('')
  const [menu, setMenu] = useState(false)
  const [modal, setModal] = useState('')
  const [toast, setToast] = useState('')
  const [projectName, setProjectName] = useState('')
  const [projectPath, setProjectPath] = useState('')
  const [providerName, setProviderName] = useState('')
  const [providerConfig, setProviderConfig] = useState('')
  const [providerCommand, setProviderCommand] = useState('codex')
  const [providerAgent, setProviderAgent] = useState('codex')
  const [agentStatuses, setAgentStatuses] = useState({})
  const [files, setFiles] = useState([])
  const [openedFile, setOpenedFile] = useState(null)
  const [fileContent, setFileContent] = useState('')
  const [fileError, setFileError] = useState('')
  const project = projects.find(x => x.id === activeProject) || projects[0]
  const provider = findProvider(providers, activeProvider)
  const providerStatus = agentStatuses[provider?.id]
  const messages = readChatHistory(chats, activeProject, activeProvider, provider?.agent)
  useEffect(() => {
    if (!project?.path || !isTauri()) return
    invoke('list_project_files', { projectPath: project.path }).then(setFiles).catch(() => setFiles([]))
  }, [project?.path])
  const openFile = async file => {
    setOpenedFile(file); setFileContent(''); setFileError('')
    try { setFileContent(await invoke('read_project_file', { projectPath: project.path, relativePath: file.path })) }
    catch (error) { setFileError(String(error)) }
  }
  const save = (key, value) => localStorage.setItem(`switchboard-${key}`, JSON.stringify(value))
  useEffect(() => { save('providers', providers) }, [providers])
  useEffect(() => {
    if (!isTauri() || providers.length === 0) return
    invoke('detect_agents', { providers }).then(items => setAgentStatuses(Object.fromEntries(items.map(item => [item.providerId, item])))).catch(() => {})
  }, [providers])
  useEffect(() => { save('active-provider', activeProvider) }, [activeProvider])
  const notify = text => { setToast(text); setTimeout(() => setToast(''), 2200) }
  const chooseDirectory = async setter => {
    try {
      const selected = await openDialog({ directory: true, multiple: false, title: 'Chọn thư mục trên máy' })
      if (typeof selected === 'string') setter(selected)
    } catch (error) { notify(`Không mở được hộp thoại chọn thư mục: ${error}`) }
  }
  const newChat = async () => {
    if (!project?.path) return
    try {
      if (isTauri()) {
        await invoke('clear_project_sessions', { projectPath: project.path })
      } else {
        const response = await fetch('/api/session/reset', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ projectPath: project.path }) })
        if (!response.ok) throw new Error('Không xoá được session Codex cũ')
      }
      const all = writeChatHistory(chats, activeProject, activeProvider, [])
      setChats(all); save('messages', all); notify('Đã tạo cuộc trò chuyện mới')
    } catch (error) { notify(`Không tạo được cuộc trò chuyện mới: ${error}`) }
  }
  const selectProject = id => { setActiveProject(id); save('active-project', id) }
  const selectProvider = id => { setActiveProvider(id); save('active-provider', id); setMenu(false); notify(`Đang dùng ${providers.find(x => x.id === id)?.name}`) }
  const move = (i, d) => { const next = reorderProviders(providers, i, d); if (next === providers) return; setProviders(next); save('providers', next) }
  const addProject = e => { e.preventDefault(); const id = `project-${Date.now()}`; const next = appendProject(projects, { id, name: projectName.trim(), path: projectPath.trim(), color: '#74a5db' }); setProjects(next); save('projects', next); selectProject(id); setProjectName(''); setProjectPath(''); setModal(''); notify('Đã thêm project') }
  const addProvider = e => { e.preventDefault(); const next = [...providers, { id: `provider-${Date.now()}`, name: providerName.trim(), vendor: providerAgent === 'claude' ? 'Claude Code' : 'Codex CLI', model: providerAgent === 'claude' ? 'Claude Code' : 'Codex', agent: providerAgent, config: providerConfig.trim(), command: providerCommand.trim() || providerAgent, state: 'idle', color: providerAgent === 'claude' ? '#d9a37c' : '#a7a1c2', enabled: true }]; setProviders(next); save('providers', next); setProviderName(''); setProviderConfig(''); setProviderCommand('codex'); setProviderAgent('codex'); setProviderConfig(''); setModal(''); notify('Đã thêm agent profile') }
  const send = async e => {
    e.preventDefault()
    if (!draft.trim() || pending) return
    const prompt = draft.trim()
    if (!isTauri() && provider?.agent === 'claude') { notify('Claude Code cần chạy trong MultiAI desktop.'); return }
    const taskId = crypto.randomUUID()
    const prior = messages
    const next = [...prior, { role: 'user', text: prompt }]
    const userChats = writeChatHistory(chats, activeProject, activeProvider, next)
    setChats(userChats); save('messages', userChats); setDraft(''); setPending(true); setRunningTask(taskId)
    try {
      let result
      if (isTauri()) {
        result = await invoke('run_codex', { request: { projectPath: project.path, prompt, providers, activeProviderId: activeProvider, taskId } })
      } else {
        const response = await fetch('/api/chat', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ projectPath: project.path, prompt, providers, activeProviderId: activeProvider }) })
        const contentType = response.headers.get('content-type') || ''
        if (!contentType.includes('application/json')) {
          throw new Error(`Local API trả về nội dung không phải JSON (HTTP ${response.status}). Hãy mở MultiAI desktop để chạy Codex CLI trực tiếp.`)
        }
        result = await response.json()
        if (!response.ok) throw new Error(result.details?.join('\n') || result.error || 'Không gọi được Codex CLI')
      }
      const answer = [...next, { role: 'assistant', provider: result.providerName, text: result.answer }]
      const all = writeChatHistory(userChats, activeProject, activeProvider, answer)
      setChats(all); save('messages', all)
      if (result.providerId !== activeProvider) { setActiveProvider(result.providerId); save('active-provider', result.providerId); notify(`Đã tự chuyển sang ${result.providerName}`) }
    } catch (error) {
      const failed = [...next, { role: 'assistant', provider: 'MultiAI', text: `Không thể nhận phản hồi từ ${provider?.agent === 'claude' ? 'Claude Code' : 'Codex CLI'}.\n\n${error.message}` }]
      const all = writeChatHistory(userChats, activeProject, activeProvider, failed)
      setChats(all); save('messages', all)
    } finally { setPending(false); setRunningTask('') }
  }
  const stopAgent = async () => {
    if (!runningTask || !isTauri()) return
    try { await invoke('cancel_agent', { taskId: runningTask }) }
    catch (error) { notify(`Không dừng được agent: ${error}`) }
  }
  const activeList = providers.filter(x => x.enabled)
  const nextProvider = activeList.find((x, i) => i > 0 && x.id !== activeProvider)

  return <main className="shell">
    <aside className="sidebar">
      <div className="brand"><span className="brand-icon"><Layers3 size={17}/></span><b>MultiAI</b><button className="icon quiet"><PanelLeftClose size={16}/></button></div>
      <button className="new-chat" onClick={newChat}><SquarePen size={15}/> Cuộc trò chuyện mới <kbd>⌘ K</kbd></button>
      <label className="search"><Search size={14}/><input value={query} onChange={e => setQuery(e.target.value)} placeholder="Tìm project..."/><kbd>⌘ F</kbd></label>
      <div className="section-label">PROJECTS<button className="icon tiny" onClick={() => setModal('project')}><Plus size={15}/></button></div>
      <nav className="projects">{projects.filter(x => x.name.toLowerCase().includes(query.toLowerCase())).map(x => <button key={x.id} className={`project ${x.id === activeProject ? 'selected' : ''}`} onClick={() => selectProject(x.id)}><i style={{ '--dot': x.color }}/>{x.name}{x.id === activeProject && <span className="active-mark"/>}</button>)}</nav>
      <div className="provider-zone"><div className="section-label">AI PROVIDERS<button className="icon tiny" onClick={() => setModal('provider')}><Plus size={15}/></button></div><button className="active-provider" onClick={() => setMenu(!menu)}><span className="provider-icon" style={{ '--color': provider.color }}>✳</span><span className="provider-label"><b>{provider.name}</b><small><i/> {statusLabel(providerStatus, isTauri())}</small></span><ChevronDown size={14} className={menu ? 'flip' : ''}/></button>
        {menu && <div className="provider-menu">{activeList.map(x => { const status = agentStatuses[x.id]; return <button key={x.id} onClick={() => selectProvider(x.id)}><span className="provider-icon mini" style={{ '--color': x.color }}>✳</span><span><b>{x.name}</b><small>{statusLabel(status, isTauri())}</small></span>{x.id === activeProvider && <Check size={14}/>}</button>})}<button className="manage" onClick={() => { setMenu(false); setModal('settings') }}><Settings2 size={14}/> Quản lý thứ tự ưu tiên</button></div>}</div>
      <div className="user"><span className="user-avatar">D</span><span><b>Developer</b><small>Local workspace</small></span><button className="icon tiny" onClick={() => setModal('settings')}><MoreHorizontal size={17}/></button></div>
    </aside>

    <section className="main"><header className="topbar"><div className="crumb"><span><Folder size={14}/>{project?.name}</span><ChevronDown size={13}/><span><GitBranch size={13}/>main</span></div><div className="top-actions"><label><i/> LOCAL</label><button className="icon"><CircleHelp size={16}/></button><button className="icon" onClick={() => setModal('settings')}><Settings2 size={16}/></button></div></header>
      <div className="work"><section className="conversation"><div className="heading"><div><div className="eyebrow">— &nbsp; WORKSPACE &nbsp; —</div><h1>{project?.name}</h1><p><Folder size={12}/>{project?.path}</p></div><button className="icon"><MoreHorizontal size={18}/></button></div>
        <div className="messages">{messages.length ? messages.map((m, i) => <article className="message" key={`${activeProject}-${i}`}><span className={`msg-avatar ${m.role}`}>{m.role === 'assistant' ? '✳' : 'T'}</span><div><header><b>{m.role === 'assistant' ? m.provider || provider.name : 'Bạn'}</b>{m.role === 'assistant' && <small>{provider.model}</small>}</header><div className="msg-text">{m.text.split(/(```[\s\S]*?```)/g).map((p, j) => p.startsWith('```') ? <pre key={j}>{p.replace(/^```\w*\n?|```$/g, '')}</pre> : <p key={j}>{p}</p>)}</div></div></article>) : <div className="empty"><span><Sparkles size={21}/></span><h2>Bắt đầu với {project?.name}</h2><p>Trao đổi với AI về code trong project này.</p><div><button onClick={() => setDraft('Tóm tắt cấu trúc project này')}>Tóm tắt cấu trúc project <ArrowRight size={13}/></button><button onClick={() => setDraft('Review những thay đổi gần đây')}>Review thay đổi gần đây <ArrowRight size={13}/></button></div></div>}</div>
        <div className="composer-wrap"><form className="composer" onSubmit={send}><textarea rows="1" value={draft} onChange={e => setDraft(e.target.value)} onKeyDown={e => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); send(e) } }} placeholder={pending ? "Codex đang làm việc..." : "Nhắn tin cho AI..."} disabled={pending}/><div><button type="button" className="icon" onClick={() => notify('Đính kèm file sẽ có khi kết nối workspace')}><Plus size={16}/></button><span/>{pending && isTauri() && <button type="button" className="icon" onClick={stopAgent} aria-label="Stop agent" title="Stop agent"><X size={15}/></button>}<button type="button" className="model" onClick={() => setMenu(true)}>✳ &nbsp;{provider.model}<ChevronDown size={13}/></button><button className="send" disabled={!draft.trim() || pending} aria-label="Gửi"><Send size={15}/></button></div></form><p className="disclaimer">AI có thể mắc lỗi. Kiểm tra lại câu trả lời trước khi áp dụng vào code.</p></div>
      </section>
      <aside className="rail"><div className="section-label">WORKSPACE</div><div className="project-card"><div className="card-top"><span><Folder size={14}/></span><button className="icon tiny" onClick={() => setModal('project')}><MoreHorizontal size={15}/></button></div><b>{project?.name}</b><small>{project?.path}</small><hr/><label>Provider đang dùng<strong><i/> {provider?.name}</strong></label><label>Fallback kế tiếp<strong>{nextProvider?.name || 'Chưa có'}</strong></label><button className="switch" onClick={() => setMenu(true)}>Chuyển provider <ArrowRight size={14}/></button></div><div className="section-label recent">EXPLORER <small>{files.length}</small></div><div className="files explorer">{files.length ? files.map(file => <button key={file.path} style={{ paddingLeft: `${4 + file.depth * 11}px` }} onClick={() => file.directory ? null : openFile(file)} title={file.path} className={file.directory ? 'folder-row' : ''}>{file.directory ? <Folder/> : <FileCode2/>}{file.name}</button>) : <p className="explorer-empty">Mở project local để xem file.</p>}</div><div className="local-note"><ShieldCheck size={14}/>Project files stay on your machine</div></aside></div>
      <footer className="status"><span><i/>Ready · {project?.path}</span><span>UTF-8 <b>JavaScript React</b> Ln 1, Col 1</span></footer>
    </section>

    {modal === 'settings' && <div className="backdrop" onMouseDown={e => { if (e.target === e.currentTarget) setModal('') }}><section className="settings"><header><div><small>SETTINGS</small><h2>AI provider priority</h2><p>Kéo thứ tự provider để cấu hình tuyến fallback.</p></div><button className="icon" onClick={() => setModal('')}><X size={18}/></button></header><div className="notice"><Sparkles size={15}/>Provider đang chọn: <b>{provider?.name}</b>. Dùng nút chuyển nhanh ở sidebar để đổi ngay.</div><div className="priority">{providers.map((x, i) => <div className={`priority-row ${x.id === activeProvider ? 'current' : ''}`} key={x.id}><span className="rank">{String(i + 1).padStart(2, '0')}</span><span className="provider-icon" style={{ '--color': x.color }}>✳</span><span className="provider-data"><b>{x.name} {x.id === activeProvider && <em>ĐANG DÙNG</em>}</b><small>{x.vendor} · {x.model} · {x.config}</small></span><span className="health"><i className={x.state}/> {x.state === 'ready' ? 'Ready' : 'Idle'}</span><button className="icon reorder" disabled={!i} onClick={() => move(i, -1)} aria-label="Tăng ưu tiên"><ArrowUp size={14}/></button><button className="icon reorder" disabled={i === providers.length - 1} onClick={() => move(i, 1)} aria-label="Giảm ưu tiên"><ArrowDown size={14}/></button><button className={`toggle ${x.enabled ? 'on' : ''}`} onClick={() => { const next = providers.map(y => y.id === x.id ? { ...y, enabled: !y.enabled } : y); setProviders(next); save('providers', next) }}><span/></button></div>)}</div><button className="add" onClick={() => setModal('provider')}><Plus size={15}/> Thêm provider</button><footer><span>Thay đổi thứ tự được lưu tự động.</span><button className="primary" onClick={() => setModal('')}>Xong</button></footer></section></div>}
    {(modal === 'project' || modal === 'provider') && <div className="backdrop" onMouseDown={e => { if (e.target === e.currentTarget) setModal('') }}><form className="form-modal" onSubmit={modal === 'project' ? addProject : addProvider}><header><div><small>{modal === 'project' ? 'WORKSPACE' : 'AI PROVIDER'}</small><h2>{modal === 'project' ? 'Thêm project' : 'Thêm cấu hình local'}</h2><p>{modal === 'project' ? 'Project trỏ đến thư mục source trên máy.' : 'Trỏ đến thư mục config đã cài trên máy.'}</p></div><button type="button" className="icon" onClick={() => setModal('')}><X size={18}/></button></header><label>{modal === 'project' ? 'Tên project' : 'Tên hiển thị'}<input autoFocus value={modal === 'project' ? projectName : providerName} onChange={e => modal === 'project' ? setProjectName(e.target.value) : setProviderName(e.target.value)} placeholder={modal === 'project' ? 'my-app' : 'Codex · Backup'}/></label><label>{modal === 'project' ? 'Đường dẫn thư mục' : 'Thư mục config'}<div className="path-picker"><input readOnly={isTauri()} value={modal === 'project' ? projectPath : providerConfig} onChange={e => modal === 'project' ? setProjectPath(e.target.value) : setProviderConfig(e.target.value)} placeholder={modal === 'project' ? 'Chưa chọn thư mục' : 'Chưa chọn thư mục config'}/>{isTauri() && <button type="button" onClick={() => chooseDirectory(modal === 'project' ? setProjectPath : setProviderConfig)}><FolderOpen size={15}/> Chọn thư mục</button>}</div></label>{modal === 'provider' && <><label>Agent CLI<select value={providerAgent} onChange={e => { const next = e.target.value; setProviderAgent(next); setProviderCommand(next) }}><option value='codex'>OpenAI Codex CLI</option><option value='claude'>Anthropic Claude Code</option></select></label><label>Tên lệnh CLI<input value={providerCommand} onChange={e => setProviderCommand(e.target.value)} placeholder="codex"/></label><p className="hint">Dùng tên wrapper nếu bạn có nhiều lệnh Codex riêng trong PATH.</p></>}<footer><button type="button" className="cancel" onClick={() => setModal('')}>Huỷ</button><button className="primary" disabled={modal === 'project' ? !projectName.trim() || !projectPath.trim() : !providerName.trim() || (providerAgent === 'codex' && !providerConfig.trim())}>{modal === 'project' ? 'Thêm project' : 'Thêm provider'}</button></footer></form></div>}
    {openedFile && <div className="backdrop" onMouseDown={e => { if (e.target === e.currentTarget) setOpenedFile(null) }}><section className="file-modal"><header><div><small>PROJECT FILE</small><h2>{openedFile.path}</h2></div><button className="icon" onClick={() => setOpenedFile(null)}><X size={18}/></button></header>{fileError ? <p className="file-error">{fileError}</p> : <pre>{fileContent || 'Loading...'}</pre>}</section></div>}
    {toast && <div className="toast"><Check size={14}/>{toast}</div>}
  </main>
}
