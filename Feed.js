.pragma library

// Each monitor hosts a separate widget. Let only one own the Tracr process.
var widgets = []

function attach(widget) {
  widgets.push(widget)
  widget.leader = widgets[0]
}

function detach(widget) {
  const index = widgets.indexOf(widget)
  if (index < 0) return
  widgets.splice(index, 1)
  if (index === 0) {
    for (const peer of widgets) peer.leader = widgets[0]
  }
}
