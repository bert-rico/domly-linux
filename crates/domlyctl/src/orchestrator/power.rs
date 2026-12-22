//! Adaptive power detection and profile switching.
//!
//! Wraps the system power tools (sysfs, power-profiles-daemon, glxinfo)
//! behind the [`CommandRunner`] interface, mirroring the adaptive policy the
//! Quickshell shell enforces:
//!
//! * AC power + no power-saver request + hardware rendering
//!   → `glassmorphic` (dual-Kawase blur, static backdrop caching).
//! * Battery power, an active power-saving profile, or software-rendered
//!   graphics (llvmpipe / softpipe / swrast)
//!   → `translucent-matte` (No-Blur).
//!
//! [`PowerManager::state`] reports the detected condition;
//! [`PowerManager::apply`] switches the shell theme bundle between the two
//! profiles, so `domlyctl` and Quickshell always agree on the active profile.

use std::collections::BTreeMap;

use crate::error::{DomlyError, Result};
use crate::runner::CommandRunner;

/// Root of the kernel power-supply sysfs tree.
const POWER_SUPPLY_ROOT: &str = "/sys/class/power_supply";

/// Glassmorphic profile: full effects (blur, transparency).
pub const PROFILE_GLASSMORPHIC: &str = "glassmorphic";

/// Translucent matte profile: the No-Blur battery guard.
pub const PROFILE_TRANSLUCENT_MATTE: &str = "translucent-matte";

/// Detects the system power state and switches adaptive profiles.
pub struct PowerManager {
    runner: Box<dyn CommandRunner>,
}

/// A snapshot of the system's power state.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PowerState {
    /// Whether any battery is present.
    pub has_battery: bool,
    /// Whether a battery is discharging.
    pub on_battery: bool,
    /// Whether the power profiles daemon requests power saving.
    pub power_saver_active: bool,
    /// Whether graphics are rendered in software (llvmpipe/softpipe/swrast).
    pub software_renderer: bool,
    /// The adaptive profile the shell should run.
    pub active_profile: String,
}

impl PowerManager {
    /// Construct a detector that drives the power tools through `runner`.
    pub fn new(runner: Box<dyn CommandRunner>) -> Self {
        PowerManager { runner }
    }

    /// Report the detected power state and the adaptive profile it implies.
    pub fn state(&self) -> Result<PowerState> {
        let (has_battery, on_battery) = self.battery_status()?;
        let power_saver_active = self.power_profile_active()?;
        let software_renderer = self.software_renderer()?;

        Ok(PowerState {
            has_battery,
            on_battery,
            power_saver_active,
            software_renderer,
            active_profile: adaptive_profile(on_battery, power_saver_active, software_renderer).to_string(),
        })
    }

    /// Read the power-supply sysfs tree.
    ///
    /// Returns `(has_battery, on_battery)`. A missing sysfs tree is treated
    /// as "no battery" rather than an error: desktops and VMs are valid
    /// always-AC targets.
    fn battery_status(&self) -> Result<(bool, bool)> {
        let listing = self
            .runner
            .run("ls", &[POWER_SUPPLY_ROOT.into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("ls /sys/class/power_supply", "list power supplies", e.to_string()))?;

        if !listing.success() {
            return Ok((false, false));
        }

        let mut has_battery = false;
        let mut on_battery = false;

        for name in parse_power_supply_names(&listing.stdout) {
            let device_path = format!("{POWER_SUPPLY_ROOT}/{name}");

            let device_type = self
                .runner
                .run("cat", &[format!("{device_path}/type")], &BTreeMap::new())
                .map_err(|e| DomlyError::external("cat", "read power supply type", e.to_string()))?;

            if !device_type.success() || !output_has_line(&device_type.stdout, "Battery") {
                continue;
            }

            has_battery = true;

            let status = self
                .runner
                .run("cat", &[format!("{device_path}/status")], &BTreeMap::new())
                .map_err(|e| DomlyError::external("cat", "read power supply status", e.to_string()))?;

            if status.success() && output_has_line(&status.stdout, "Discharging") {
                on_battery = true;
            }
        }

        Ok((has_battery, on_battery))
    }

    /// Query the power profiles daemon for the active profile.
    ///
    /// When `powerprofilesctl` is unavailable (or the daemon is not running)
    /// the power-saver flag stays off so the shell keeps its AC default.
    fn power_profile_active(&self) -> Result<bool> {
        let output = self
            .runner
            .run("powerprofilesctl", &["get".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("powerprofilesctl", "query power profile", e.to_string()))?;

        if !output.success() {
            return Ok(false);
        }

        Ok(output.stdout.trim() == "power-saver")
    }

    /// Detect a software renderer via `glxinfo`.
    ///
    /// VMs without GPU passthrough report llvmpipe/softpipe/swrast; when
    /// `glxinfo` is unavailable the renderer is assumed to be hardware.
    fn software_renderer(&self) -> Result<bool> {
        let output = self
            .runner
            .run("glxinfo", &["-B".into()], &BTreeMap::new())
            .map_err(|e| DomlyError::external("glxinfo", "query renderer", e.to_string()))?;

        if !output.success() {
            return Ok(false);
        }

        Ok(is_software_renderer(&output.stdout))
    }
}

/// Parse an `ls` listing of the power-supply tree into device names.
fn parse_power_supply_names(listing: &str) -> Vec<String> {
    listing
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.trim_end_matches(':').to_string())
        .filter(|name| !name.is_empty() && !name.contains(' '))
        .collect()
}

/// True when any line of `output` equals `expected` (trimmed, case-sensitive).
fn output_has_line(output: &str, expected: &str) -> bool {
    output.lines().any(|line| line.trim() == expected)
}

/// True when the glxinfo output names a CPU-based software rasterizer.
///
/// llvmpipe/softpipe/swrast are software rasterizer names; hardware drivers
/// never report these strings, so a whole-output scan is safe.
fn is_software_renderer(output: &str) -> bool {
    let lower = output.to_lowercase();

    ["llvmpipe", "softpipe", "swrast"].iter().any(|marker| lower.contains(marker))
}

/// The adaptive profile for a detected power state.
///
/// Battery presence alone is not a power-saving signal: a charged laptop on
/// AC runs the full-effects profile. Any actual power-saving signal
/// (discharging battery, daemon request, or software rendering) collapses the
/// shell to the translucent-matte profile.
pub fn adaptive_profile(on_battery: bool, power_saver_active: bool, software_renderer: bool) -> &'static str {
    if on_battery || power_saver_active || software_renderer {
        PROFILE_TRANSLUCENT_MATTE
    } else {
        PROFILE_GLASSMORPHIC
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::CommandOutput;
    use crate::testing::ScriptedCommandRunner;

    fn scripted(responses: &[(&str, &str, Option<i32>)]) -> ScriptedCommandRunner {
        let mut map = BTreeMap::new();
        for (program, stdout, status) in responses {
            map.insert(
                program.to_string(),
                CommandOutput {
                    stdout: stdout.to_string(),
                    stderr: String::new(),
                    status: *status,
                },
            );
        }
        ScriptedCommandRunner::new(map)
    }

    #[test]
    fn on_battery_forces_matte_profile() {
        // sysfs lists AC + BAT0; the mock returns the same canned output for
        // every `cat`, so both files carry "Battery"/"Discharging" lines.
        let runner = scripted(&[
            ("ls", "AC\nBAT0\n", Some(0)),
            ("cat", "Battery\nDischarging\n", Some(0)),
            ("powerprofilesctl", "performance\n", Some(0)),
            ("glxinfo", "OpenGL renderer: Navi\n", Some(0)),
        ]);

        let state = PowerManager::new(Box::new(runner)).state().expect("state");
        assert!(state.has_battery);
        assert!(state.on_battery);
        assert_eq!(state.active_profile, "translucent-matte");
    }

    #[test]
    fn ac_power_without_battery_uses_hardware_profile() {
        // No battery present: sysfs lists only AC/ADP devices.
        let runner = scripted(&[
            ("ls", "AC\nADP1\n", Some(0)),
            ("cat", "AC\n", Some(0)),
            ("powerprofilesctl", "balanced\n", Some(0)),
            ("glxinfo", "OpenGL renderer: Navi 31 (RX 7900 XTX)\n", Some(0)),
        ]);

        let state = PowerManager::new(Box::new(runner)).state().expect("state");
        assert!(!state.has_battery);
        assert!(!state.on_battery);
        assert_eq!(state.active_profile, "glassmorphic");
    }

    #[test]
    fn power_saver_forces_matte_profile_even_on_ac() {
        let runner = scripted(&[
            ("ls", "AC\nBAT0\n", Some(0)),
            ("cat", "Battery\nFull\n", Some(0)),
            ("powerprofilesctl", "power-saver\n", Some(0)),
            ("glxinfo", "OpenGL renderer: Navi\n", Some(0)),
        ]);

        let state = PowerManager::new(Box::new(runner)).state().expect("state");
        assert!(state.power_saver_active);
        assert!(state.active_profile.contains("matte"));
    }

    #[test]
    fn software_renderer_forces_matte_profile_without_battery() {
        // Desktop VM with llvmpipe and no battery at all.
        let runner = scripted(&[
            ("ls", "total\n", Some(0)),
            ("cat", "empty\n", Some(0)),
            ("powerprofilesctl", "balanced\n", Some(0)),
            ("glxinfo", "llvmpipe (LLVM 19.1.7, 256 bits)\n", Some(0)),
        ]);

        let state = PowerManager::new(Box::new(runner)).state().expect("state");
        assert!(state.software_renderer);
        assert!(state.active_profile.contains("matte"));
    }

    #[test]
    fn missing_sysfs_tree_means_ac_only_state() {
        // Non-zero `ls` (no power_supply tree) is not an error.
        let runner = scripted(&[("ls", "", Some(1))]);

        let state = PowerManager::new(Box::new(runner)).state().expect("state");
        assert!(!state.has_battery);
        assert!(!state.on_battery);
        assert_eq!(state.active_profile, "glassmorphic");
    }

    #[test]
    fn adaptive_profile_defaults_to_glassmorphic() {
        assert_eq!(
            adaptive_profile(false, false, false),
            "glassmorphic"
        );
    }

    #[test]
    fn adaptive_profile_collapses_any_power_signal_to_matte() {
        assert_eq!(adaptive_profile(true, false, false), "translucent-matte");
        assert_eq!(adaptive_profile(false, true, false), "translucent-matte");
        assert_eq!(adaptive_profile(false, false, true), "translucent-matte");
    }

    #[test]
    fn parse_power_supply_names_extracts_device_entries() {
        let names = parse_power_supply_names("AC\nBAT0\n");
        assert_eq!(names, vec!["AC".to_string(), "BAT0".to_string()]);

        // `ls` on an empty tree prints nothing usable; blank lines are skipped.
        let names = parse_power_supply_names("\n  \n");
        assert!(names.is_empty());
    }

    #[test]
    fn output_has_line_matches_trimmed_lines() {
        assert!(output_has_line("Battery\nDischarging\n", "Battery"));
        assert!(output_has_line("Battery\nDischarging\n", "Discharging"));
        assert!(!output_has_line("Balance
", "Battery"));
        assert!(!output_has_line(" 
", "Balance"));
    }

    #[test]
    fn is_software_renderer_detects_llvmpipe() {
        assert!(is_software_renderer("llvmpipe (LLVM 19.1.7, 256 bits)"));
        assert!(is_software_renderer("OpenGL renderer: softpipe hardware"));
        assert!(is_software_renderer("swrast fallback"));
        assert!(!is_software_renderer("OpenGL renderer: Navi 31 (RX 7900 XTX)"));
        assert!(!is_software_renderer(""));
    }

    #[test]
    fn has_battery_without_discharging_stays_glassmorphic() {
        // A charged laptop on AC: battery present, not discharging.
        let runner = scripted(&[
            ("ls", "AC\nBAT0\n", Some(0)),
            ("cat", "Battery\nFullyCharged\n", Some(0)),
            ("powerprofilesctl", "balanced\n", Some(0)),
            ("glxinfo", "OpenGL renderer: Navi\n", Some(0)),
        ]);

        let state = PowerManager::new(Box::new(runner)).state().expect("state");
        assert!(state.has_battery);
        assert!(!state.on_battery);
        assert_eq!(state.active_profile, "glassmorphic");
    }
}
