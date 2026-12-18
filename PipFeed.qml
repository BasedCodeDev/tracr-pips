import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import "Feed.js" as Feed

Item {
  id: root
  visible: false
  property var sessions: []
  property var leader: null
  Component.onCompleted: Feed.attach(root)
  Component.onDestruction: Feed.detach(root)
  readonly property var agents: leader ? leader.sessions : []
  function focusSession(token) {
    if (token) Quickshell.execDetached([feed.command[0], "--focus", token])
  }

  // Quickshell can learn a toplevel before its IPC metadata arrives.
  Connections {
    target: Hyprland
    function onRawEvent(event) {
      if (root.leader === root && ["openwindow", "movewindow", "movewindowv2",
          "moveworkspacev2", "changeworkspaceid"].includes(event.name)) settle.restart()
    }
  }
  Timer {
    id: settle
    interval: 100
    running: root.leader === root
    onTriggered: Hyprland.refreshToplevels()
  }

  Process {
    id: feed
    command: [decodeURIComponent(Qt.resolvedUrl("tracr-pips").toString().replace(/^file:\/\//, ""))]
    running: root.leader === root
    stdout: SplitParser {
      onRead: function(line) {
        try {
          const rows = JSON.parse(line)
          if (Array.isArray(rows)) root.sessions = rows
        } catch (e) { console.warn("Invalid Tracr snapshot") }
      }
    }
    onExited: {
      root.sessions = []
      if (root.leader === root) retry.restart()
    }
  }
  Timer {
    id: retry
    interval: 5000
    onTriggered: if (root.leader === root) feed.running = true
  }
}
