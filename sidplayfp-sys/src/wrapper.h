#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct SidPlayFp SidPlayFp;
typedef struct SidTune SidTune;
typedef struct SidTuneInfo SidTuneInfo;
typedef struct ReSIDfpBuilder ReSIDfpBuilder;
typedef struct sidbuilder sidbuilder;

#define MONO 1
#define STEREO 2
typedef uint32_t SidConfig_playback_t;

#define MOS6581 0
#define MOS8580 1
typedef uint32_t SidConfig_sid_model_t;

#define INTERPOLATE 0
#define RESAMPLE_INTERPOLATE 1
typedef uint32_t SidConfig_sampling_method_t;

typedef struct {
    uint32_t frequency;
    SidConfig_playback_t playback;
    SidConfig_sid_model_t defaultSidModel;
    bool forceSidModel;
    sidbuilder* sidEmulation;
    SidConfig_sampling_method_t samplingMethod;
    bool fastSampling;
    bool digiBoost; // Added
} SidConfig;

SidPlayFp* SidPlayFp_new();
void SidPlayFp_delete(SidPlayFp* p);
bool SidPlayFp_config(SidPlayFp* p, const SidConfig* cfg);
bool SidPlayFp_load(SidPlayFp* p, SidTune* tune);
void SidPlayFp_mute(SidPlayFp* p, uint32_t sid, uint32_t voice, bool enable);
uint32_t SidPlayFp_play(SidPlayFp* p, int16_t* buffer, uint32_t samples);
const char* SidPlayFp_error(SidPlayFp* p);
uint32_t SidPlayFp_timeMs(SidPlayFp* p);

SidTune* SidTune_new(const char* path);
void SidTune_delete(SidTune* p);
const SidTuneInfo* SidTune_getInfo(SidTune* p);
void SidTune_selectSong(SidTune* p, uint32_t song);
const char* SidTune_MD5(SidTune* p);

const char* SidTuneInfo_infoString(const SidTuneInfo* p, uint32_t index);
uint32_t SidTuneInfo_songs(const SidTuneInfo* p);
uint32_t SidTuneInfo_startSong(const SidTuneInfo* p);

ReSIDfpBuilder* ReSIDfpBuilder_new(const char* name);
void ReSIDfpBuilder_delete(ReSIDfpBuilder* p);
uint32_t ReSIDfpBuilder_create(ReSIDfpBuilder* p, uint32_t n);
uint32_t ReSIDfpBuilder_getStatus(ReSIDfpBuilder* p);
const char* ReSIDfpBuilder_error(ReSIDfpBuilder* p);
void ReSIDfpBuilder_filter6581Curve(ReSIDfpBuilder* p, double curve);
void ReSIDfpBuilder_filter8580Curve(ReSIDfpBuilder* p, double curve);
sidbuilder* ReSIDfpBuilder_as_sidbuilder(ReSIDfpBuilder* p);

#ifdef __cplusplus
}
#endif
