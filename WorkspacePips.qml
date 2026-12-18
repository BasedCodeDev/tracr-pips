import QtQuick
import qs.Commons
import qs.Ui
import "Mapping.js" as Mapping

Item {
  id: root
  required property var host
  required property var feed
  required property var workspace
  readonly property var agents: Mapping.forWorkspace(feed.agents, workspace, host.monitorName)
  readonly property bool vertical: host.vertical
  readonly property int step: Style.space(12)
  readonly property int span: agents.length ? agents.length * step + Style.space(4) : 0
  implicitWidth: vertical ? host.barSize : span
  implicitHeight: vertical ? span : host.barSize
  visible: agents.length > 0
  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  readonly property string frames: "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"
  property int frame: 0
  Timer {
    interval: Math.max(1, Style.duration(100))
    running: Style.duration(100) > 0 && !root.host.underFullscreen
             && root.agents.some(a => a.status === "Running")
    repeat: true
    onTriggered: root.frame = (root.frame + 1) % root.frames.length
  }

  Grid {
    anchors.centerIn: parent
    columns: root.vertical ? 1 : Math.max(1, root.agents.length)
    Repeater {
      model: root.agents.length
      WidgetButton {
        required property int index
        readonly property var agent: root.agents[index] ?? ({})
        readonly property string statusName: agent.status ?? ""
        bar: root.host.bar
        width: root.vertical ? root.host.barSize : root.step
        height: root.vertical ? root.step : root.host.barSize
        horizontalMargin: 0
        verticalPadding: 0
        pressable: !!agent.target
        pressFeedbackButtons: Qt.LeftButton
        onPressed: function(button) {
          if (button === Qt.LeftButton && agent.target)
            root.feed.focusSession(agent.target)
        }
        onWheelMoved: function(delta) { root.host.scrollWorkspaces(delta) }
        centerFigures: false
        labelVisible: false
        Text {
          anchors.centerIn: parent
          anchors.verticalCenterOffset: parent.statusName === "Running" ? Style.spaceReal(1.5) : 0
          scale: parent.pressScale
          textFormat: Text.PlainText
          font.family: parent.fontFamily
          font.pixelSize: parent.statusName === "Idle" ? Style.space(11) : Style.font.body
          text: parent.text
          color: parent.foreground
        }
        text: statusName === "Running" ? root.frames[root.frame]
            : statusName === "Idle" ? "○" : statusName === "Finished" ? "✓"
            : statusName === "Error" ? "!" : "?"
        foreground: statusName === "Running" ? "#73e59b"
                  : statusName === "Idle" ? "#ffffaa" : statusName === "Finished" ? "#bea0ff"
                  : statusName === "Error" ? "#ff616e" : "#ffa500"
        tooltipText: strings.t("tooltip").arg(strings.t(statusName)).arg(agent.title ?? "")
      }
    }
  }
}
