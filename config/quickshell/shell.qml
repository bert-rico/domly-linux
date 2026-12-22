// =============================================================================
// DomlyOS — Quickshell main configuration
// =============================================================================
// Single-process QML shell for Hyprland desktop
//
// References:
//   ADR-009 — Declarative monorepo layout
//   Phase 2 — Glassmorphic Desktop Shell
// =============================================================================

import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Services.UPower
import Quickshell.Wayland
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Shapes
import QtQuick.Window

// =============================================================================
// Main shell window
// =============================================================================

ShellRoot {
    id: shellRoot

    // =========================================================================
    // Properties
    // =========================================================================

    property bool showDock: false
    property bool showLauncher: false
    property bool showNotificationCenter: false
    property bool showLockScreen: false
    property bool showPolkitDialog: false

    property string currentWorkspace: "1"
    property string currentWindow: ""

    // =========================================================================
    // Power & renderer detection (Phase 2: Adaptive glass auto-switch)
    // =========================================================================
    //
    // Three independent signals determine the adaptive profile:
    //   * UPower D-Bus state — whether the system is on battery power.
    //   * power-profiles-daemon — whether a power-saver profile is requested.
    //   * the GL renderer string — llvmpipe/softpipe/swrast indicate
    //     software-rendered graphics (no GPU acceleration / virtualized GPU).
    //
    // All three are live signals: the shell switches profile the moment the
    // power state changes, with no polling and no restart required.

    // Power state properties (live, reactive bindings)
    readonly property bool onBattery: UPower.onBattery

    // power-profiles-daemon: the active system power profile.
    readonly property bool onPowerSaver:
        PowerProfiles.profile === PowerProfile.PowerSaver

    // Renderer detection: glxinfo -B is probed once at shell start; the
    // renderer string never changes during a session.
    property string glRendererInfo: ""

    Process {
        id: rendererProbe
        command: ["glxinfo", "-B"]
        running: true

        stdout: StdioCollector {
            onStreamFinished: shellRoot.glRendererInfo = this.text
        }
    }

    readonly property bool isSoftwareRenderer: hasSoftwareRendererName(glRendererInfo)

    // Determine active profile based on power state
    readonly property string activeProfile:
        (onBattery || onPowerSaver || isSoftwareRenderer)
            ? "translucent-matte"
            : "glassmorphic"

    // Detect software rasterizer names in a glxinfo renderer string.
    function hasSoftwareRendererName(renderer) {
        const lower = renderer.toLowerCase();
        return lower.includes("llvmpipe")
            || lower.includes("softpipe")
            || lower.includes("swrast");
    }

    // =========================================================================
    // Theme and appearance
    // =========================================================================

    // Profile-specific colors and effects
    readonly property color glassmorphicAccent: "#33ccff"
    readonly property color glassmorphicBackground: "#111111"
    readonly property color matteAccent: "#33ccff"
    readonly property color matteBackground: "#1a1a1a"

    // Effective properties based on active profile
    readonly property color accentColor:
        activeProfile === "glassmorphic" ? glassmorphicAccent : matteAccent
    readonly property color backgroundColor:
        activeProfile === "glassmorphic" ? glassmorphicBackground : matteBackground
    readonly property color textColor: "#ffffff"
    readonly property color secondaryTextColor: "#cccccc"

    readonly property int borderRadius: 8
    readonly property int blurLevel:
        activeProfile === "glassmorphic" ? 6 : 0
    readonly property int animationDuration: 200

    // =========================================================================
    // Top bar
    // =========================================================================

    Loader {
        id: topBarLoader
        sourceComponent: topBar
    }

    // =========================================================================
    // Dock
    // =========================================================================

    Loader {
        id: dockLoader
        sourceComponent: dock
    }

    // =========================================================================
    // Launcher
    // =========================================================================

    Loader {
        id: launcherLoader
        sourceComponent: launcher
    }

    // =========================================================================
    // Notification center
    // =========================================================================

    Loader {
        id: notificationCenterLoader
        sourceComponent: notificationCenter
    }

    // =========================================================================
    // Lock screen
    // =========================================================================

    Loader {
        id: lockScreenLoader
        sourceComponent: lockScreen
    }

    // =========================================================================
    // Polkit authentication dialog
    // =========================================================================

    Loader {
        id: polkitDialogLoader
        sourceComponent: polkitDialog
    }

    // =========================================================================
    // OSDs (volume, brightness)
    // =========================================================================

    Loader {
        id: osdLoader
        sourceComponent: osd
    }

    // =========================================================================
    // Window manager integration
    // =========================================================================

    // Workspaces
    readonly property var workspaces: {
        var result = [];
        for (var i = 1; i <= 10; i++) {
            result.push({
                id: i.toString(),
                label: i.toString(),
                active: i === 1
            });
        }
        return result;
    }

    // Windows
    readonly property var windows: [
        { title: "Terminal", class: "foot", icon: "terminal" },
        { title: "Firefox", class: "firefox", icon: "browser" },
        { title: "Files", class: "nautilus", icon: "folder" }
    ]

    // =========================================================================
    // System monitoring
    // =========================================================================

    // RAM pressure
    property int ramPressure: 0
    readonly property int totalRAM: 0
    readonly property int usedRAM: 0

    // GPU VRAM allocation
    property int gpuVramAllocation: 0
    readonly property int totalVRAM: 0

    // Active GGUF model status
    property string activeModel: ""
    property bool modelActive: false

    // =========================================================================
    // Functions
    // =========================================================================

    function toggleDock() {
        showDock = !showDock
    }

    function toggleLauncher() {
        showLauncher = !showLauncher
    }

    function toggleNotificationCenter() {
        showNotificationCenter = !showNotificationCenter
    }

    function toggleLockScreen() {
        showLockScreen = !showLockScreen
    }

    function togglePolkitDialog() {
        showPolkitDialog = !showPolkitDialog
    }

    function evictAIModels() {
        // Placeholder for AI model eviction
        console.log("Evicting AI models...")
    }

    function switchWorkspace(workspaceId) {
        currentWorkspace = workspaceId.toString()
        // Placeholder for workspace switching logic
    }

    // =========================================================================
    // Components
    // =========================================================================

    // Top bar component
    Component {
        id: topBar
        Item {
            id: topBarContainer
            height: 32
            width: parent.width

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95

                // Blur effect
                ShaderEffect {
                    anchors.fill: parent
                    sourceItem: topBarContainer
                    property real radius: 6
                    property real opacity: 0.95
                }
            }

            // Workspaces
            Row {
                id: workspacesRow
                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                spacing: 4
                height: parent.height

                Repeater {
                    model: workspaces

                    Rectangle {
                        width: 32
                        height: parent.height
                        color: active ? "#33ccff" : "transparent"
                        border.color: active ? "#33ccff" : "transparent"
                        border.width: 1

                        Text {
                            anchors.centerIn: parent
                            text: modelData.label
                            color: modelData.active ? "#ffffff" : "#cccccc"
                            font.family: "sans-serif"
                            font.size: 12
                        }
                    }
                }
            }

            // Clock
            Text {
                id: clock
                anchors.centerIn: parent
                text: Qt.formatDateTime(new Date(), "hh:mm AP")
                color: "#ffffff"
                font.family: "sans-serif"
                font.size: 12
            }

            // System tray
            Row {
                id: systemTray
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                spacing: 8
                height: parent.height

                // Compute Pill (placeholder)
                Rectangle {
                    width: 120
                    height: parent.height
                    color: "#33ccff"
                    border.color: "#33ccff"
                    border.width: 1
                    radius: 4

                    Text {
                        anchors.centerIn: parent
                        text: "RAM: " + ramPressure + "%"
                        color: "#ffffff"
                        font.family: "sans-serif"
                        font.size: 10
                    }
                }

                // Notification indicator
                Rectangle {
                    width: 24
                    height: parent.height
                    color: showNotificationCenter ? "#33ccff" : "transparent"

                    Text {
                        anchors.centerIn: parent
                        text: "🔔"
                        color: "#ffffff"
                        font.size: 12
                    }
                }
            }
        }
    }

    // Dock component
    Component {
        id: dock
        Item {
            id: dockContainer
            width: parent.width
            height: 64

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95

                // Blur effect
                ShaderEffect {
                    anchors.fill: parent
                    sourceItem: dockContainer
                    property real radius: 6
                    property real opacity: 0.95
                }
            }

            // App launcher
            Row {
                anchors.centerIn: parent
                spacing: 8

                Repeater {
                    model: windows

                    Rectangle {
                        width: 48
                        height: 48
                        color: "#33ccff"
                        border.color: "#33ccff"
                        border.width: 1
                        radius: 8

                        Text {
                            anchors.centerIn: parent
                            text: modelData.icon
                            color: "#ffffff"
                            font.size: 24
                        }
                    }
                }
            }
        }
    }

    // Launcher component
    Component {
        id: launcher
        Item {
            id: launcherContainer
            width: parent.width
            height: parent.height

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95
            }

            // Search bar
            TextField {
                id: searchField
                anchors.centerIn: parent
                width: parent.width * 0.7
                height: 48
                placeholderText: "Type to search..."
                color: "#ffffff"
                font.family: "sans-serif"
                font.size: 16

                background: Rectangle {
                    color: "#33ccff"
                    border.color: "#33ccff"
                    border.width: 1
                    radius: 8
                }
            }
        }
    }

    // Notification center component
    Component {
        id: notificationCenter
        Item {
            id: notificationContainer
            width: parent.width
            height: parent.height

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95
            }

            // Notifications
            ListView {
                anchors.fill: parent
                model: [] // Placeholder for notifications
                delegate: Rectangle {
                    width: parent.width
                    height: 64
                    color: "#33ccff"
                    border.color: "#33ccff"
                    border.width: 1
                    radius: 8

                    Text {
                        anchors.centerIn: parent
                        text: modelData.title || "Notification"
                        color: "#ffffff"
                        font.family: "sans-serif"
                        font.size: 12
                    }
                }
            }
        }
    }

    // Lock screen component
    Component {
        id: lockScreen
        Item {
            id: lockScreenContainer
            width: parent.width
            height: parent.height

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95
            }

            // Password field
            TextField {
                id: passwordField
                anchors.centerIn: parent
                width: parent.width * 0.3
                height: 48
                echoMode: TextInput.Password
                placeholderText: "Enter password"
                color: "#ffffff"
                font.family: "sans-serif"
                font.size: 16

                background: Rectangle {
                    color: "#33ccff"
                    border.color: "#33ccff"
                    border.width: 1
                    radius: 8
                }
            }
        }
    }

    // Polkit authentication dialog component
    Component {
        id: polkitDialog
        Item {
            id: polkitDialogContainer
            width: parent.width
            height: parent.height

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95
            }

            // Password field
            TextField {
                id: polkitPasswordField
                anchors.centerIn: parent
                width: parent.width * 0.3
                height: 48
                echoMode: TextInput.Password
                placeholderText: "Enter password for authentication"
                color: "#ffffff"
                font.family: "sans-serif"
                font.size: 16

                background: Rectangle {
                    color: "#33ccff"
                    border.color: "#33ccff"
                    border.width: 1
                    radius: 8
                }
            }
        }
    }

    // OSD component
    Component {
        id: osd
        Item {
            id: osdContainer
            width: parent.width
            height: parent.height

            // Background
            Rectangle {
                anchors.fill: parent
                color: "#111111"
                opacity: 0.95
            }

            // OSD content
            Text {
                anchors.centerIn: parent
                text: "OSD"
                color: "#ffffff"
                font.family: "sans-serif"
                font.size: 24
            }
        }
    }
}