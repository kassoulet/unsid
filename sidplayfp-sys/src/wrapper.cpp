#include <sidplayfp/sidplayfp.h>
#include <sidplayfp/SidTune.h>
#include <sidplayfp/SidTuneInfo.h>
#include <sidplayfp/SidConfig.h>
#include <sidplayfp/builders/residfp.h>
#include <stdint.h>
#include <string.h>

// This must match the layout in wrapper.h
typedef struct {
    uint32_t frequency;
    uint32_t playback;
    uint32_t defaultSidModel;
    bool forceSidModel;
    sidbuilder* sidEmulation;
    uint32_t samplingMethod;
    bool fastSampling;
    bool digiBoost;
} C_SidConfig;

extern "C" {

// ── SidPlayFp ────────────────────────────────────────────────────────────────

sidplayfp* SidPlayFp_new() {
    return new sidplayfp();
}

void SidPlayFp_delete(sidplayfp* p) {
    delete p;
}

bool SidPlayFp_config(sidplayfp* p, const C_SidConfig* c_cfg) {
    SidConfig cfg;
    cfg.frequency = c_cfg->frequency;
    cfg.playback = (SidConfig::playback_t)c_cfg->playback;
    cfg.defaultSidModel = (SidConfig::sid_model_t)c_cfg->defaultSidModel;
    cfg.forceSidModel = c_cfg->forceSidModel;
    cfg.sidEmulation = c_cfg->sidEmulation;
    cfg.samplingMethod = (SidConfig::sampling_method_t)c_cfg->samplingMethod;
    cfg.fastSampling = c_cfg->fastSampling;
    cfg.digiBoost = c_cfg->digiBoost;
    return p->config(cfg);
}

bool SidPlayFp_load(sidplayfp* p, SidTune* tune) {
    return p->load(tune);
}

void SidPlayFp_mute(sidplayfp* p, uint32_t sid, uint32_t voice, bool enable) {
    p->mute(sid, voice, enable);
}

uint32_t SidPlayFp_play(sidplayfp* p, int16_t* buffer, uint32_t samples) {
    return p->play(buffer, samples);
}

const char* SidPlayFp_error(sidplayfp* p) {
    return p->error();
}

uint32_t SidPlayFp_timeMs(sidplayfp* p) {
    return p->timeMs();
}

// ── SidTune ──────────────────────────────────────────────────────────────────

SidTune* SidTune_new(const char* path) {
    return new SidTune(path);
}

void SidTune_delete(SidTune* p) {
    delete p;
}

const SidTuneInfo* SidTune_getInfo(SidTune* p) {
    return p->getInfo();
}

void SidTune_selectSong(SidTune* p, uint32_t song) {
    p->selectSong(song);
}

const char* SidTuneInfo_infoString(const SidTuneInfo* p, uint32_t index) {
    return p->infoString(index);
}

uint32_t SidTuneInfo_songs(const SidTuneInfo* p) {
    return p->songs();
}

uint32_t SidTuneInfo_startSong(const SidTuneInfo* p) {
    return p->startSong();
}

// ── ReSIDfpBuilder ───────────────────────────────────────────────────────────

ReSIDfpBuilder* ReSIDfpBuilder_new(const char* name) {
    return new ReSIDfpBuilder(name);
}

void ReSIDfpBuilder_delete(ReSIDfpBuilder* p) {
    delete p;
}

uint32_t ReSIDfpBuilder_create(ReSIDfpBuilder* p, uint32_t n) {
    return p->create(n);
}

uint32_t ReSIDfpBuilder_getStatus(ReSIDfpBuilder* p) {
    (void)p;
    return 1;
}

const char* ReSIDfpBuilder_error(ReSIDfpBuilder* p) {
    (void)p;
    return "";
}

void ReSIDfpBuilder_filter6581Curve(ReSIDfpBuilder* p, double curve) {
    p->filter6581Curve(curve);
}

void ReSIDfpBuilder_filter8580Curve(ReSIDfpBuilder* p, double curve) {
    p->filter8580Curve(curve);
}

sidbuilder* ReSIDfpBuilder_as_sidbuilder(ReSIDfpBuilder* p) {
    return p;
}

// ── Song Length Helper ───────────────────────────────────────────────────────

const char* SidTune_MD5(SidTune* p) {
    return p->createMD5New();
}

} // extern "C"
