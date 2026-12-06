// Synthetic fixture built with the upstream C header, independently of the Rust parser.
#include <stdio.h>
#include <string.h>
#include "bridge.h"

int main(int argc, char **argv)
{
    if (argc != 3) return 1;
    static SwoftyTelemetryFeed official;
    official.version = 2;
    official.size = sizeof official;
    official.seq = 2;
    official.frame = 900;
    official.session.version = 2;
    official.session.participant_count = 2;
    official.session.player_index = 1;
    for (unsigned i = 0; i < 24; ++i) {
        official.cars[i].version = 2;
        official.participants[i].version = 2;
    }
    official.cars[1].version = 2;
    official.cars[1].speed = 50;
    official.cars[1].rpm = 9000;
    official.participants[1].version = 2;
    strcpy(official.participants[1].name, "Local Driver");
    static HaloFeed bridge;
    bridge.version = HALO_BRIDGE_VERSION;
    bridge.size = sizeof bridge;
    bridge.seq = 2;
    bridge.frame = 900;
    bridge.producer = 123;
    bridge.epoch = 7;
    SwoftyLiveSession *s = &bridge.session;
    s->version = SWOFTY_LIVE_VERSION;
    s->size = sizeof *s;
    s->have = SWOFTY_LIVE_SHAVE_TYPE | SWOFTY_LIVE_SHAVE_CARS | SWOFTY_LIVE_SHAVE_PLAYER |
              SWOFTY_LIVE_SHAVE_WATCHED | SWOFTY_LIVE_SHAVE_TRACK_LENGTH | SWOFTY_LIVE_SHAVE_HUD;
    s->type = 15;
    s->cars = s->racers = 2;
    s->player = s->subject = 1;
    s->watched = -1;
    s->generation = 3;
    s->track_length_m = 5000;
    s->hud_visible = 1;
    strcpy(s->track_name, "custom_track");
    for (unsigned i = 0; i < 2; ++i) {
        HaloCar *out = &bridge.cars[i];
        SwoftyLiveCar *c = &out->car;
        c->version = SWOFTY_LIVE_VERSION;
        c->size = sizeof *c;
        c->have = SWOFTY_LIVE_HAVE_SPEED | SWOFTY_LIVE_HAVE_RPM | SWOFTY_LIVE_HAVE_GEAR |
                  SWOFTY_LIVE_HAVE_PEDALS | SWOFTY_LIVE_HAVE_ERS_STORE | SWOFTY_LIVE_HAVE_ERS_MODE |
                  SWOFTY_LIVE_HAVE_PROGRESS | SWOFTY_LIVE_HAVE_CLASS | SWOFTY_LIVE_HAVE_PENALTIES |
                  SWOFTY_LIVE_HAVE_GAP_AHEAD;
        c->vehicle = i;
        c->participant = UINT32_MAX;
        c->flags = SWOFTY_LIVE_CAR_RACER | (i == 1 ? SWOFTY_LIVE_CAR_PLAYER : 0);
        c->speed = 50;
        c->rpm = 9000;
        c->rpm_limit = 15000;
        c->gear = 5;
        c->throttle = .75f;
        c->brake = .1f;
        c->ers_store = 2000000;
        c->ers_capacity = 4000000;
        c->ers_mode = 3;
        c->lap = 4;
        c->lap_m = 1250;
        c->position = i + 1;
        c->result_status = 2;
        c->gap_ahead_ms = 1234;
        out->turn.version = SWOFTY_LIVE_VERSION;
        out->turn.size = sizeof out->turn;
        out->turn.number = 3;
        out->turn.source = SWOFTY_LIVE_TURN_OFFICIAL;
        out->turn.distance_ahead_m = 100;
        strcpy(out->turn.label, "3");
        strcpy(out->name, i == 1 ? "Local Driver" : "Other Driver");
    }
    FILE *f = fopen(argv[1], "wb");
    if (!f) return 2;
    int ok = fwrite(&official, sizeof official, 1, f) == 1;
    ok &= fclose(f) == 0;
    f = fopen(argv[2], "wb");
    if (!f) return 3;
    ok &= fwrite(&bridge, sizeof bridge, 1, f) == 1;
    ok &= fclose(f) == 0;
    return ok ? 0 : 4;
}
