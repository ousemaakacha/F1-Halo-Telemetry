use serde::{Serialize, ser::SerializeMap};

/// Only conditions present in this project's envelope or the documented SDK are checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(usize)]
pub enum ReadFailure {
    MappingNotFound,
    MappingOpenFailed,
    MappingViewFailed,
    HeaderNotInitialized,
    UnsupportedEnvelopeVersion,
    InvalidMappingSize,
    SnapshotBusy,
    SnapshotInconsistent,
    StaleSnapshot,
    UnsupportedStructVersion,
    IncompatibleStructSize,
    InvalidVehicle,
    InvalidSessionCounts,
    InvalidPlayer,
    InvalidWatched,
    InvalidOfficialSession,
    PublisherNotReady,
}
const REASONS: [ReadFailure; 17] = [
    ReadFailure::MappingNotFound,
    ReadFailure::MappingOpenFailed,
    ReadFailure::MappingViewFailed,
    ReadFailure::HeaderNotInitialized,
    ReadFailure::UnsupportedEnvelopeVersion,
    ReadFailure::InvalidMappingSize,
    ReadFailure::SnapshotBusy,
    ReadFailure::SnapshotInconsistent,
    ReadFailure::StaleSnapshot,
    ReadFailure::UnsupportedStructVersion,
    ReadFailure::IncompatibleStructSize,
    ReadFailure::InvalidVehicle,
    ReadFailure::InvalidSessionCounts,
    ReadFailure::InvalidPlayer,
    ReadFailure::InvalidWatched,
    ReadFailure::InvalidOfficialSession,
    ReadFailure::PublisherNotReady,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ReadRejection {
    pub reason: ReadFailure,
    pub offset: Option<usize>,
    pub observed: Option<u64>,
    pub expected: Option<u64>,
}
impl ReadRejection {
    pub(super) fn condition(reason: ReadFailure) -> Self {
        Self {
            reason,
            offset: None,
            observed: None,
            expected: None,
        }
    }
    pub(super) fn field(reason: ReadFailure, offset: usize, observed: u64, expected: u64) -> Self {
        Self {
            reason,
            offset: Some(offset),
            observed: Some(observed),
            expected: Some(expected),
        }
    }
}
fn serialize_counts<S: serde::Serializer>(
    values: &[u64; 17],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(REASONS.len()))?;
    for (reason, value) in REASONS.into_iter().zip(values) {
        map.serialize_entry(&format!("{reason:?}"), value)?;
    }
    map.end()
}

/// Times are microseconds since this reader/source epoch began, not the game clock.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct ReaderDiagnostics {
    pub expected_envelope_version: u32,
    pub expected_bytes: usize,
    pub supported_struct_version_max: u32,
    pub observed_envelope_version: Option<u32>,
    pub observed_struct_version: Option<u32>,
    pub header_declared_bytes: Option<u32>,
    pub coherent_changed_snapshots: u64,
    pub validated_snapshots: u64,
    pub duplicate_snapshots: u64,
    pub duplicate_provider_frames: u64,
    pub unavailable_publications: u64,
    pub rejected_reads: u64,
    pub busy_reads: u64,
    pub inconsistent_reads: u64,
    pub open_attempts: u64,
    pub successful_opens: u64,
    pub reconnections: u64,
    pub retry_in_us: Option<u64>,
    pub provider_restarts: u64,
    pub last_validated_us: Option<u64>,
    pub last_rejected_us: Option<u64>,
    pub age_since_validated_us: Option<u64>,
    pub last_accepted_frame_us: Option<u64>,
    pub age_since_accepted_frame_us: Option<u64>,
    pub last_rejection: Option<ReadRejection>,
    pub last_validation_failure: Option<ReadRejection>,
    #[serde(serialize_with = "serialize_counts")]
    pub rejection_counts: [u64; 17],
}
