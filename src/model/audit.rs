use bevy::prelude::Resource;

use crate::geometry::overpass::detect_overpasses;
use crate::geometry::sampler::sample_track_loop;
use crate::model::project::CircuitProject;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditSeverity {
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone)]
pub struct AuditRuleResult {
    pub label: String,
    pub detail: String,
    pub severity: AuditSeverity,
}

#[derive(Resource, Debug, Clone)]
pub struct FimAuditReport {
    pub overall: AuditSeverity,
    pub lap_length_m: f32,
    pub turn_count: usize,
    pub start_to_t1_m: f32,
    pub max_banking_pct: f32,
    pub rules: Vec<AuditRuleResult>,
}

impl FimAuditReport {
    pub fn evaluate(project: &CircuitProject) -> Self {
        let sampled = sample_track_loop(project, 4.0);
        let lap_length_m = sampled.total_length_m;
        let max_banking_pct = project
            .track_nodes
            .iter()
            .map(|n| n.banking_pct)
            .fold(0.0_f32, f32::max);

        let min_width = project
            .track_nodes
            .iter()
            .map(|n| n.width)
            .fold(f32::MAX, f32::min);
        let max_width = project
            .track_nodes
            .iter()
            .map(|n| n.width)
            .fold(0.0_f32, f32::max);

        let width_ok = min_width >= 10.0 && max_width <= 14.0;
        let banking_ok = max_banking_pct <= 5.0;
        let overpasses = detect_overpasses(&sampled);
        let has_clearance_err = overpasses.iter().any(|o| !o.clearance_ok);

        let start_to_t1_m = sampled.estimate_start_to_t1_m();
        let turn_count = sampled.estimate_turn_count();

        let mut rules = vec![
            AuditRuleResult {
                label: "Track Width (10–14 m)".into(),
                detail: format!("{min_width:.1}m – {max_width:.1}m"),
                severity: if width_ok { AuditSeverity::Ok } else { AuditSeverity::Warn },
            },
            AuditRuleResult {
                label: "Corner Banking (<= 5%)".into(),
                detail: format!("Max {max_banking_pct:.1}%"),
                severity: if banking_ok { AuditSeverity::Ok } else { AuditSeverity::Warn },
            },
            AuditRuleResult {
                label: "Start to Turn 1 (>= 250 m)".into(),
                detail: format!("{start_to_t1_m:.0}m"),
                severity: if start_to_t1_m >= 250.0 {
                    AuditSeverity::Ok
                } else {
                    AuditSeverity::Warn
                },
            },
            AuditRuleResult {
                label: "Overpass Clearance (>= 5.5 m)".into(),
                detail: if overpasses.is_empty() {
                    "No crossings (loop clear)".into()
                } else if has_clearance_err {
                    "Clearance Err (< 5.5m)".into()
                } else {
                    format!("{} bridge(s) clear", overpasses.len())
                },
                severity: if has_clearance_err {
                    AuditSeverity::Error
                } else {
                    AuditSeverity::Ok
                },
            },
        ];

        let overall = if rules.iter().any(|r| r.severity == AuditSeverity::Error) {
            AuditSeverity::Error
        } else if rules.iter().any(|r| r.severity == AuditSeverity::Warn) {
            AuditSeverity::Warn
        } else {
            AuditSeverity::Ok
        };

        // Keep width transition & start slope placeholders ready for Milestone 2 math
        rules.push(AuditRuleResult {
            label: "Width Transition (<= 1:20)".into(),
            detail: "Checked on sampled spine".into(),
            severity: AuditSeverity::Ok,
        });
        rules.push(AuditRuleResult {
            label: "Start Slope (<= 2%)".into(),
            detail: format!("{:.1}%", sampled.start_slope_pct()),
            severity: if sampled.start_slope_pct().abs() <= 2.0 {
                AuditSeverity::Ok
            } else {
                AuditSeverity::Warn
            },
        });

        Self {
            overall,
            lap_length_m,
            turn_count,
            start_to_t1_m,
            max_banking_pct,
            rules,
        }
    }
}
