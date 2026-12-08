// This project's IPC envelope. The enclosed types come from the public MIT SDK.
#pragma once
#include <swofty_api.h>

#define HALO_BRIDGE_VERSION 1
#define HALO_BRIDGE_NAME L"Local\\F1HaloSwoftyLive"

typedef struct HaloCar {
    SwoftyLiveCar car;
    SwoftyLiveCarDetail detail;
    SwoftyLiveTurn turn;
    char name[128];
} HaloCar;

typedef struct HaloFeed {
    uint32_t version, size;
    uint64_t seq, frame, producer, epoch;
    SwoftyLiveSession session;
    HaloCar cars[SWOFTY_LIVE_MAX_CARS];
} HaloFeed;

// Fail compilation when the upstream ABI no longer matches the Rust byte reader.
_Static_assert(SWOFTY_TELEMETRY_VERSION == 2, "telemetry version");
_Static_assert(SWOFTY_LIVE_VERSION == 7, "Live version: review new SDK before upgrading");
_Static_assert(SWOFTY_LIVE_MAX_CARS == 32, "Live capacity");
_Static_assert(sizeof(SwoftyTelemetryFeed) == 6920, "official feed size");
_Static_assert(offsetof(SwoftyTelemetryFeed, cars) == 104, "official cars");
_Static_assert(offsetof(SwoftyTelemetryFeed, participants) == 4712, "official participants");
_Static_assert(sizeof(SwoftyLiveCar) == 208, "Live car size");
_Static_assert(offsetof(SwoftyLiveCar, speed) == 28, "speed");
_Static_assert(offsetof(SwoftyLiveCar, ers_store) == 92, "ERS");
_Static_assert(offsetof(SwoftyLiveCar, lap) == 132, "lap");
_Static_assert(offsetof(SwoftyLiveCar, steer) == 56, "steering");
_Static_assert(offsetof(SwoftyLiveCar, world_pos) == 68, "world position");
_Static_assert(offsetof(SwoftyLiveCar, world_vel) == 80, "world velocity");
_Static_assert(offsetof(SwoftyLiveCar, result_status) == 148, "result");
_Static_assert(sizeof(SwoftyLiveSession) == 440, "Live session size");
_Static_assert(offsetof(SwoftyLiveSession, track_name) == 60, "track name");
_Static_assert(offsetof(SwoftyLiveSession, hud_visible) == 432, "HUD visibility");
_Static_assert(sizeof(SwoftyLiveCarDetail) == 160, "Live detail size");
_Static_assert(offsetof(SwoftyLiveCarDetail, lap_flags) == 23, "lap validity");
_Static_assert(offsetof(SwoftyLiveCarDetail, current_lap_ms) == 44, "running lap clock");
_Static_assert(offsetof(SwoftyLiveCarDetail, last_lap_ms) == 56, "previous lap clock");
_Static_assert(offsetof(SwoftyLiveCarDetail, driver_status) == 95, "driver status");
_Static_assert(sizeof(SwoftyLiveTurn) == 48, "Live turn size");
_Static_assert(sizeof(HaloCar) == 544, "bridge car stride");
_Static_assert(offsetof(HaloFeed, session) == 40, "bridge session");
_Static_assert(offsetof(HaloFeed, cars) == 480, "bridge cars");
_Static_assert(sizeof(HaloFeed) == 17888, "bridge size");
