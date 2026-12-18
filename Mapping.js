// Read through the QML bindings on each workspace and toplevel so moves
// update both groups even when the agent snapshot hasn't changed.
function forWorkspace(agents, workspace, monitorName) {
  if (!workspace || !workspace.monitor || workspace.monitor.name !== monitorName) return []
  const windows = workspace.toplevels.values
  const ids = new Set()
  for (let i = 0; i < windows.length; ++i) {
    const ipc = windows[i].lastIpcObject
    if (ipc && ipc.stableId) ids.add(String(ipc.stableId))
  }
  return agents.filter(agent => ids.has(agent.window))
}
