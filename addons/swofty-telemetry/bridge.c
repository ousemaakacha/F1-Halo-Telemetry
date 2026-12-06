#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <string.h>
#include "bridge.h"

static const SwoftyApi *api;
static const SwoftyLive *live;
static HANDLE mapping;
static HaloFeed *view;
static HaloFeed scratch;
static uint64_t epoch = 1, producer, inactive_frame;
static int official_on;
static uint32_t tokens[4];
static unsigned token_count;
static void boundary(const SwoftyEvent *event, void *user);
static void frame(double dt, void *user);

static int subscribe(void)
{
    const char *names[] = {SWOFTY_EVENT_SESSION_START, SWOFTY_EVENT_SESSION_END, SWOFTY_EVENT_RESULTS};
    for (unsigned i = 0; i < 3; ++i) {
        if (api->events->subscribe(names[i], boundary, NULL, &tokens[i]) != SWOFTY_ASSET_OK)
            return 0;
        ++token_count;
    }
    if (api->events->on_frame(frame, NULL, &tokens[3]) != SWOFTY_ASSET_OK)
        return 0;
    ++token_count;
    return 1;
}

static void boundary(const SwoftyEvent *event, void *user)
{
    (void)event;
    (void)user;
    ++epoch;
}

static void frame(double dt, void *user)
{
    (void)dt;
    (void)user;
    if (!official_on && api->telemetry && api->telemetry->shared_memory) {
        const char *name = NULL;
        official_on = api->telemetry->shared_memory(&name) == SWOFTY_ASSET_OK;
        if (official_on)
            api->log("[f1-halo] official feed enabled: %s", name ? name : "");
    }
    if (!live) {
        HMODULE core = GetModuleHandleW(L"swofty_core.dll");
        SwoftyCoreLiveFn get = core ? (SwoftyCoreLiveFn)(void *)GetProcAddress(core, "SwoftyCoreLive") : NULL;
        if (get)
            live = get();
    }
    memset(&scratch, 0, sizeof scratch);
    scratch.producer = producer;
    scratch.epoch = epoch;
    scratch.frame = ++inactive_frame;
    if (live && live->version >= 1 && live->seq && live->session && live->car && live->available && live->available()) {
        uint64_t before = 0, after = 0;
        if (live->seq(&before) != SWOFTY_ASSET_OK ||
            live->session(&scratch.session) != SWOFTY_ASSET_OK)
            return;
        for (uint32_t i = 0; i < SWOFTY_LIVE_MAX_CARS; ++i) {
            HaloCar *c = &scratch.cars[i];
            if (live->car(i, &c->car) != SWOFTY_ASSET_OK) {
                memset(c, 0, sizeof *c);
                continue;
            }
            if (live->version >= 6 && live->car_detail &&
                live->car_detail(i, &c->detail) != SWOFTY_ASSET_OK)
                memset(&c->detail, 0, sizeof c->detail);
            if (live->turn && live->turn(i, &c->turn) != SWOFTY_ASSET_OK)
                memset(&c->turn, 0, sizeof c->turn);
            if (live->version >= 2 && live->driver_name &&
                live->driver_name(i, c->name, sizeof c->name) != SWOFTY_ASSET_OK)
                memset(c->name, 0, sizeof c->name);
        }
        if (live->seq(&after) != SWOFTY_ASSET_OK || before != after)
            return;
        scratch.frame = after;
    }
    // One flow-thread writer. Interlocked operations bracket the copy with full barriers.
    InterlockedIncrement64((volatile LONG64 *)&view->seq);
    memcpy((char *)view + 16, (const char *)&scratch + 16, sizeof scratch - 16);
    InterlockedIncrement64((volatile LONG64 *)&view->seq);
}

__declspec(dllexport) const uint32_t SwoftyAddonApi = 5;

__declspec(dllexport) int SwoftyAddonInit(const SwoftyApi *a)
{
    if (!a || a->version < 5 || !a->log || !a->events || !a->events->on_frame ||
        !a->events->subscribe || !a->events->unsubscribe)
        return 0;
    api = a;
    LARGE_INTEGER counter;
    QueryPerformanceCounter(&counter);
    producer = ((uint64_t)GetCurrentProcessId() << 32) ^ (uint64_t)counter.QuadPart;
    mapping = CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, sizeof(HaloFeed), HALO_BRIDGE_NAME);
    if (!mapping)
        return 0;
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        // A consumer may briefly retain the previous producer's mapping after a restart.
        api->log("[f1-halo] reinitialising existing bridge mapping");
    }
    view = MapViewOfFile(mapping, FILE_MAP_WRITE, 0, 0, sizeof(HaloFeed));
    if (!view) {
        CloseHandle(mapping);
        mapping = NULL;
        return 0;
    }
    InterlockedExchange64((volatile LONG64 *)&view->seq, 1);
    view->version = HALO_BRIDGE_VERSION;
    view->size = sizeof(HaloFeed);
    memset((char *)view + 16, 0, sizeof(HaloFeed) - 16);
    InterlockedExchange64((volatile LONG64 *)&view->seq, 2);
    if (!subscribe()) {
        for (unsigned i = 0; i < token_count; ++i)
            a->events->unsubscribe(tokens[i]);
        UnmapViewOfFile(view);
        CloseHandle(mapping);
        view = NULL;
        mapping = NULL;
        return 0;
    }
    a->log("[f1-halo] Live bridge enabled: Local\\F1HaloSwoftyLive v1");
    return 1;
}

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved)
{
    (void)instance;
    (void)reserved;
    if (reason == DLL_PROCESS_DETACH) {
        // Swofty loads native addons for the process lifetime; no SDK calls under loader lock.
        if (view) UnmapViewOfFile(view);
        if (mapping) CloseHandle(mapping);
    }
    return TRUE;
}
