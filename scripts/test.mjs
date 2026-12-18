import assert from "node:assert/strict"
import { readFileSync, accessSync, constants } from "node:fs"
import vm from "node:vm"

const read = name => readFileSync(new URL("../" + name, import.meta.url), "utf8")
const mapping = vm.runInThisContext(read("Mapping.js") + "\nforWorkspace")
const agents = ["aa","bb","cc","dd"].map(window => ({ window }))
const top = stableId => ({ lastIpcObject: { stableId } })
const ws = (name, values) => ({ monitor: {name}, toplevels: {values} })
const left = ws("A", [top("bb"), top("aa"), {}, top("unrelated")])
const right = ws("B", [top("cc")])
assert.deepEqual(mapping(agents, left, "A"), agents.slice(0,2))
assert.deepEqual(mapping(agents, left, "B"), [])
assert.deepEqual(mapping(agents, null, "A"), [])
right.toplevels.values.push(left.toplevels.values.shift())
assert.deepEqual(mapping(agents, left, "A"), [agents[0]])
assert.deepEqual(mapping(agents, right, "B"), agents.slice(1,3))
right.monitor.name = "A"
assert.deepEqual(mapping(agents, right, "B"), [])
assert.deepEqual(mapping(agents, right, "A"), agents.slice(1,3))
const manifest = JSON.parse(read("manifest.json"))
assert.equal(manifest.omarchy.clonedFrom, "omarchy.workspaces")
assert.equal(manifest.entryPoints.barWidget, "Workspaces.qml")
assert.equal(manifest.barWidget.allowMultiple, false)
const widget = read("Workspaces.qml")
for (const control of ["root.cycleLayout()", "root.focusWorkspace(modelData)", "root.scrollWorkspaces(delta)", 'target: "omarchy.workspaces"', "WorkspacePips {"])
  assert.ok(widget.includes(control), control)
// Item.focus is a boolean in QML. Exercise the real handler with that property
// present and verify the arguments handed to Quickshell, without changing focus.
const feedSource = read("PipFeed.qml")
assert.doesNotMatch(feedSource, /function\s+focus\s*\(/)
const method = feedSource.match(/function focusSession\(token\) \{[^}]*\}/)?.[0]
const handler = read("WorkspacePips.qml").match(/onPressed:\s*(function\(button\) \{[^}]*\})/)?.[1]
assert.ok(method && handler, "Expected a pip press handler and focusSession method")
const calls = []
const context = vm.createContext({
  Qt: { LeftButton: 1 }, agent: { target: "session token" },
  feed: { command: ["tracr-pips"] },
  Quickshell: { execDetached: args => calls.push([...args]) }
})
context.root = { feed: { focus: false, focusSession: vm.runInContext(`(${method})`, context) } }
const press = vm.runInContext(`(${handler})`, context)
press(2)
press(1)
context.agent.target = ""
press(1)
assert.deepEqual(calls, [["tracr-pips", "--focus", "session token"]])
accessSync(new URL("../tracr-pips", import.meta.url), constants.X_OK)
console.log("Workspace mapping, moves, controls and package checks passed")
