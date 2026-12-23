/* A Windows app that uses ASIO as a DAW does: finds the driver, opens it, asks
   for the smallest delay it offers, and plays. Says what it found.
   Built and run by test-asio.sh. Layouts are ASIO 2's. */
#include <windows.h>
#include <stdio.h>

typedef struct { LONG isInput, channelNum; void *buffers[2]; } BufferInfo;
typedef struct { void (*swap)(LONG, LONG); void (*rate)(double); LONG (*message)(LONG, LONG, void *, double *); void *(*swapTime)(void *, LONG, LONG); } Callbacks;
typedef struct Asio Asio;
typedef struct {
    HRESULT (WINAPI *QueryInterface)(Asio *, REFIID, void **);
    ULONG (WINAPI *AddRef)(Asio *), (WINAPI *Release)(Asio *);
    LONG (*init)(Asio *, void *);
    void (*getDriverName)(Asio *, char *);
    LONG (*getDriverVersion)(Asio *);
    void (*getErrorMessage)(Asio *, char *);
    LONG (*start)(Asio *), (*stop)(Asio *);
    LONG (*getChannels)(Asio *, LONG *, LONG *);
    LONG (*getLatencies)(Asio *, LONG *, LONG *);
    LONG (*getBufferSize)(Asio *, LONG *, LONG *, LONG *, LONG *);
    LONG (*canSampleRate)(Asio *, double);
    LONG (*getSampleRate)(Asio *, double *);
    LONG (*setSampleRate)(Asio *, double);
    LONG (*getClockSources)(Asio *, void *, LONG *);
    LONG (*setClockSource)(Asio *, LONG);
    LONG (*getSamplePosition)(Asio *, void *, void *);
    LONG (*getChannelInfo)(Asio *, void *);
    LONG (*createBuffers)(Asio *, BufferInfo *, LONG, LONG, Callbacks *);
    LONG (*disposeBuffers)(Asio *);
} Methods;
struct Asio { const Methods *m; };

static BufferInfo out[2];
static LONG size;
static volatile LONG blocks;
static void swap(LONG half, LONG direct) {
    (void)direct;
    /* loud in both of the layouts it could be: 32-bit whole numbers or floats */
    for (int c = 0; c < 2; ++c)
        for (LONG i = 0; i < size; ++i) ((LONG *)out[c].buffers[half])[i] = (i / 16) % 2 ? 0x3E800000 : 0;
    InterlockedIncrement(&blocks);
}
static void rate(double r) { (void)r; }
static LONG message(LONG what, LONG value, void *p, double *d) { (void)value; (void)p; (void)d; return what == 1 ? 0 : what == 2 ? 2 : 0; }
static void *swap_time(void *t, LONG half, LONG direct) { swap(half, direct); return t; }

int main(void) {
    char id[64] = ""; DWORD n = sizeof id;
    if (RegGetValueA(HKEY_LOCAL_MACHINE, "Software\\ASIO\\WineASIO", "CLSID", RRF_RT_REG_SZ, NULL, id, &n)) return puts("no driver"), 1;
    WCHAR wide[64]; MultiByteToWideChar(CP_ACP, 0, id, -1, wide, 64);
    CLSID clsid; Asio *a = NULL;
    CoInitialize(NULL);
    if (CLSIDFromString(wide, &clsid) || CoCreateInstance(&clsid, NULL, CLSCTX_INPROC_SERVER, &clsid, (void **)&a)) return puts("it doesn't load"), 1;
    if (!a->m->init(a, NULL)) return puts("it doesn't open"), 1;
    LONG ins = 0, outs = 0, least = 0, most = 0, best = 0, step = 0; double hz = 0;
    a->m->getChannels(a, &ins, &outs);
    a->m->getBufferSize(a, &least, &most, &best, &step);
    a->m->getSampleRate(a, &hz);
    printf("%ld in, %ld out, %ld samples at %.0f Hz\n", ins, outs, best, hz);
    size = best;
    out[0].channelNum = 0; out[1].channelNum = 1;
    static Callbacks calls = { swap, rate, message, swap_time };
    if (outs < 2 || a->m->createBuffers(a, out, 2, size, &calls)) return puts("no buffers"), 1;
    if (a->m->start(a)) return puts("it doesn't start"), 1;
    fflush(stdout);
    Sleep(4000);
    printf("%s\n", blocks > 100 ? "playing" : "silent");
    printf("%ld blocks\n", blocks);
    a->m->stop(a); a->m->disposeBuffers(a); a->m->Release(a);
    return blocks > 100 ? 0 : 1;
}
