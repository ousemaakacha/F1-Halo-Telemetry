use super::{ComparisonConditions, Lap};
use crate::intelligence::model::{Channel, Frame, Source};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub struct MetadataStamp {
    pub source: Source,
    pub frame: u32,
    pub received_us: u64,
    pub timeline: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct MetadataChange {
    pub field: String,
    pub previous_value: serde_json::Value,
    pub current_value: serde_json::Value,
    pub previous_observation: Option<MetadataStamp>,
    pub current_observation: Option<MetadataStamp>,
    pub compared_us: u64,
}

pub(super) fn stamps(frame: &Frame) -> [Option<MetadataStamp>; 5] {
    fn stamp<T>(channel: Option<&Channel<T>>, frame: &Frame) -> Option<MetadataStamp> {
        channel.map(|v| MetadataStamp {
            source: v.source,
            frame: v.frame,
            received_us: frame.captured_us.saturating_sub(v.age_us),
            timeline: frame.context.identity.timeline,
        })
    }
    [
        stamp(frame.extra.setup.as_ref(), frame),
        stamp(frame.extra.conditions.as_ref(), frame),
        stamp(frame.extra.resources.as_ref(), frame),
        stamp(frame.extra.resources.as_ref(), frame),
        stamp(frame.extra.tyre_state.as_ref(), frame),
    ]
}

impl Lap {
    pub(super) fn observe_comparison(&mut self, frame: &Frame) {
        let before = self.conditions;
        let after = ComparisonConditions::observed(frame);
        let observed_stamps = stamps(frame);
        if self.conditions.update(frame) {
            let first = !self.reasons.contains(&"comparison_conditions_changed");
            self.reject("comparison_conditions_changed");
            if first {
                let values = [
                    (
                        "setup",
                        serde_json::to_value(before.setup).unwrap(),
                        serde_json::to_value(after.setup).unwrap(),
                    ),
                    (
                        "weather",
                        serde_json::to_value(before.weather).unwrap(),
                        serde_json::to_value(after.weather).unwrap(),
                    ),
                    (
                        "traction_control",
                        serde_json::to_value(before.traction_control).unwrap(),
                        serde_json::to_value(after.traction_control).unwrap(),
                    ),
                    (
                        "abs",
                        serde_json::to_value(before.abs).unwrap(),
                        serde_json::to_value(after.abs).unwrap(),
                    ),
                    (
                        "actual_compound",
                        serde_json::to_value(before.actual_compound).unwrap(),
                        serde_json::to_value(after.actual_compound).unwrap(),
                    ),
                ];
                let event = self.events.last_mut().unwrap();
                for (index, (name, old, new)) in values.into_iter().enumerate() {
                    if old.is_null() || new.is_null() || old == new {
                        continue;
                    }
                    if name == "setup" {
                        for (field, old_value) in old.as_object().unwrap() {
                            let new_value = &new[field];
                            if old_value != new_value {
                                event.metadata_changes.push(MetadataChange {
                                    field: format!("setup.{field}"),
                                    previous_value: old_value.clone(),
                                    current_value: new_value.clone(),
                                    previous_observation: self.condition_stamps[index],
                                    current_observation: observed_stamps[index],
                                    compared_us: frame.captured_us,
                                });
                            }
                        }
                    } else {
                        event.metadata_changes.push(MetadataChange {
                            field: name.into(),
                            previous_value: old,
                            current_value: new,
                            previous_observation: self.condition_stamps[index],
                            current_observation: observed_stamps[index],
                            compared_us: frame.captured_us,
                        });
                    }
                }
            }
        }
        let stored = self.conditions;
        let matching = [
            stored.setup == after.setup,
            stored.weather == after.weather,
            stored.traction_control == after.traction_control,
            stored.abs == after.abs,
            stored.actual_compound == after.actual_compound,
        ];
        for (index, stamp) in observed_stamps.into_iter().enumerate() {
            if matching[index] && stamp.is_some() {
                self.condition_stamps[index] = stamp;
            }
        }
    }
}
