#define SDL_MAIN_HANDLED
#include <SDL3/SDL.h>
#include <SDL3/SDL_main.h>
#include <cairo/cairo.h>
#include <string>
#include <cmath>
#include <cstdio>
#include <unordered_map>
#include <algorithm>
#include <vector>
#include <cstdint>
#ifdef __EMSCRIPTEN__
#include <emscripten.h>
EM_JS(void, web_persist, (), { Module["saveProfiles"](); });
EM_JS(void, web_stopped, (), { Module["stopped"](); });
#endif
using namespace std;

static SDL_Window *window;
static SDL_Renderer *renderer;
static cairo_t *ctx;
static cairo_surface_t *surface;
struct Texture {
  SDL_Texture *t;
  float w, h, ox, oy;
};
static unordered_map<uint64_t, Texture> sprites;
static unordered_map<string, Texture> labels;
static constexpr float W = 1440, H = 810;
static void begin(int w, int h) {
  surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, w, h);
  ctx = cairo_create(surface);
}
static Texture finish(float ox = 0, float oy = 0) {
  cairo_surface_flush(surface);
  int w = cairo_image_surface_get_width(surface), h = cairo_image_surface_get_height(surface);

  // Cairo draws premultiplied pixels. Convert once, so the SDL software fallback can use fast standard
  // blending.
  auto *pixels = (uint32_t *)cairo_image_surface_get_data(surface);
  for (int i = 0; i < w * h; i++) {
    unsigned p = pixels[i], a = p >> 24;
    if (!a || a == 255)
      continue;
    pixels[i] = (a << 24) | ((((p >> 16) & 255) * 255 / a) << 16) | ((((p >> 8) & 255) * 255 / a) << 8) |
                ((p & 255) * 255 / a);
  }
  auto *temp = SDL_CreateSurfaceFrom(w, h, SDL_PIXELFORMAT_ARGB8888, cairo_image_surface_get_data(surface),
                                     cairo_image_surface_get_stride(surface));
  auto *t = SDL_CreateTextureFromSurface(renderer, temp);
  SDL_DestroySurface(temp);
  cairo_destroy(ctx);
  cairo_surface_destroy(surface);
  SDL_SetTextureBlendMode(t, SDL_BLENDMODE_BLEND);
  return {t, float(w), float(h), ox, oy};
}
static void paint(Texture t, float x, float y, float z, float alpha, float rot = 0) {
  SDL_FRect r{x - t.ox * z, y - t.oy * z, t.w * z, t.h * z};
  SDL_SetTextureAlphaModFloat(t.t, alpha);
  SDL_SetTextureColorModFloat(t.t, 1, 1, 1);
  if (!rot)
    SDL_RenderTexture(renderer, t.t, nullptr, &r);
  else {
    SDL_FPoint o{t.ox * z, t.oy * z};
    SDL_RenderTextureRotated(renderer, t.t, nullptr, &r, rot, &o, SDL_FLIP_NONE);
  }
}
#include "paint.hpp"
extern "C" {
#ifdef _WIN32
void startup_stage(const char *message);
#else
static void startup_stage(const char *) {}
#endif
bool boot(bool headless, bool compatibility) {
  // Rust owns the native entry point on both platforms.
  SDL_SetMainReady();
  const bool dummy = headless && !getenv("FREIGHT_GPU");
  if (dummy)
    SDL_SetHint(SDL_HINT_VIDEO_DRIVER, "dummy");
  if (compatibility)
    SDL_SetHintWithPriority(SDL_HINT_FRAMEBUFFER_ACCELERATION, "0", SDL_HINT_OVERRIDE);
  SDL_SetAppMetadata("Cold Freight", FREIGHT_VERSION, "io.coldfreight.game");
  SDL_SetHint(SDL_HINT_APP_ID, "cold-freight");
  startup_stage("Starting SDL video");
  if (!SDL_Init(SDL_INIT_VIDEO))
    return false;
  startup_stage("Loading bundled fonts");
  if (!openFonts())
    return SDL_SetError("Could not load the bundled fonts.");
  startup_stage("Opening window");
  const bool full = headless && getenv("FREIGHT_1080");
  int w = full ? 1920 : 1440, h = full ? 1080 : 810;
  SDL_Rect desktop;
  if (!headless && SDL_GetDisplayUsableBounds(SDL_GetPrimaryDisplay(), &desktop)) {
    // Leave room for the taskbar and window frame on smaller laptop screens.
    int units = min({90, (desktop.w - 32) / 16, (desktop.h - 64) / 9});
    if (units > 0) {
      w = units * 16;
      h = units * 9;
    }
  }
  SDL_WindowFlags flags = SDL_WINDOW_RESIZABLE | (headless ? SDL_WINDOW_HIDDEN : 0);
#ifdef __EMSCRIPTEN__
  flags |= SDL_WINDOW_FILL_DOCUMENT;
#endif
  window = SDL_CreateWindow("Cold Freight", w, h, flags);
  if (!window)
    return false;
  const bool software = dummy || compatibility;
  startup_stage(software ? "Starting software renderer" : "Starting display renderer");
  renderer = SDL_CreateRenderer(window, software ? "software" : nullptr);
  if (!renderer && !software) {
    startup_stage(SDL_GetError());
    startup_stage("Retrying with software rendering");
    SDL_SetHintWithPriority(SDL_HINT_FRAMEBUFFER_ACCELERATION, "0", SDL_HINT_OVERRIDE);
    renderer = SDL_CreateRenderer(window, "software");
  }
  if (!renderer)
    return false;
  startup_stage(SDL_GetRendererName(renderer));
  SDL_SetRenderLogicalPresentation(renderer, 1440, 810, SDL_LOGICAL_PRESENTATION_LETTERBOX);
  SDL_SetRenderDrawBlendMode(renderer, SDL_BLENDMODE_BLEND);
  SDL_SetRenderVSync(renderer, headless ? 0 : 1);
  startup_stage("Preparing effects");
  // Damage overlays, dust and fire are shared across every raid. Never
  // construct their Cairo gradients on the first hostile shot.
  for (auto [kind, count] : {pair{18, 2}, pair{19, 3}, pair{22, 5}}) {
    for (int v = 0; v < count; v++) {
      auto key = (uint64_t(kind) << 56) | (uint64_t(v) << 40);
      sprites.emplace(key, make_art(kind, v, 0, 0));
    }
  }
  fprintf(stderr, "Cold Freight · SDL3 %s / %s\n", SDL_GetCurrentVideoDriver(),
          SDL_GetRendererName(renderer));
  if (!compatibility) {
    startup_stage("Loading district art");
    prefetch();
  }
  return true;
}
const char *error_msg() { return SDL_GetError(); }
void shutdown_game() {
  closeArt();
  SDL_DestroyRenderer(renderer);
  SDL_DestroyWindow(window);
  SDL_Quit();
}
struct Input {
  int kind, key;
  float x, y;
  char text[32]{};
};
void text_mode(bool active) {
  if (active)
    SDL_StartTextInput(window);
  else
    SDL_StopTextInput(window);
}
bool next_event(Input *event) {
  SDL_Event ev;
  while (SDL_PollEvent(&ev)) {
    SDL_ConvertEventToRenderCoordinates(renderer, &ev);
    switch (ev.type) {
    case SDL_EVENT_QUIT:
      *event = {1, 0, 0, 0};
      return true;
    case SDL_EVENT_WINDOW_FOCUS_LOST:
      *event = {2, 0, 0, 0};
      return true;
    case SDL_EVENT_TEXT_INPUT:
      *event = {9, 0, 0, 0};
      SDL_strlcpy(event->text, ev.text.text, sizeof(event->text));
      return true;
    case SDL_EVENT_KEY_UP:
    case SDL_EVENT_KEY_DOWN:
      if (ev.key.repeat && !(ev.key.key == SDLK_BACKSPACE && SDL_TextInputActive(window)))
        continue;
      if (ev.key.key == SDLK_F11 && ev.key.down) {
        SDL_SetWindowFullscreen(window, !(SDL_GetWindowFlags(window) & SDL_WINDOW_FULLSCREEN));
        continue;
      }
      *event = {ev.key.down ? 3 : 4, int(ev.key.scancode), 0, 0};
      return true;
    case SDL_EVENT_MOUSE_MOTION:
      *event = {5, 0, ev.motion.x, ev.motion.y};
      return true;
    case SDL_EVENT_MOUSE_BUTTON_UP:
    case SDL_EVENT_MOUSE_BUTTON_DOWN:
      *event = {ev.button.down ? 6 : 7, ev.button.button, ev.button.x, ev.button.y};
      return true;
    case SDL_EVENT_MOUSE_WHEEL:
      *event = {8, 0, ev.wheel.mouse_x, ev.wheel.y};
      return true;
    default:
      break;
    }
  }
  return false;
}
// The isolated verifier sends a real SDL text event through the same
// translation path used for keyboard input from the desktop.
bool verify_text_event(const char *text, Input *input) {
  text_mode(true);
  // Drain the preceding frame, including SDL's end-of-poll sentinel.
  while (next_event(input)) {
  }
  SDL_Event e{};
  e.type = SDL_EVENT_TEXT_INPUT;
  e.text.windowID = SDL_GetWindowID(window);
  e.text.text = text;
  bool got = false;
  if (SDL_TextInputActive(window) && SDL_PushEvent(&e)) {
    while (next_event(input)) {
      if (input->kind == 9) {
        got = true;
        break;
      }
    }
  }
  text_mode(false);
  return got;
}
void frame_begin(bool playing) {
  crew::slot = 0;
  static bool hidden = false;
  if (playing != hidden) {
    if (playing)
      SDL_HideCursor();
    else
      SDL_ShowCursor();
    hidden = playing;
  }
  SDL_SetRenderDrawColor(renderer, 11, 17, 21, 255);
  SDL_RenderClear(renderer);
  int ow, oh;
  SDL_GetRenderOutputSize(renderer, &ow, &oh);
  float scale = clamp(min(ow / W, oh / H), .65f, 2.5f);
  if (scale != textScale || labels.size() > 600) {
    textScale = scale;
    for (auto &it : labels)
      SDL_DestroyTexture(it.second.t);
    labels.clear();
  }
}
void frame_end() { SDL_RenderPresent(renderer); }
void sync_draw() {
  SDL_Rect one{0, 0, 1, 1};
  auto *read = SDL_RenderReadPixels(renderer, &one);
  if (read)
    SDL_DestroySurface(read);
}
static int last_skin = -1;
void discard_map(int next_skin) {
  if (last_skin == next_skin && next_skin >= 0)
    return;
  last_skin = next_skin;
  for (auto it = sprites.begin(); it != sprites.end();) {
    int kind = it->first >> 56;
    if (kind == 18 || kind == 19 || kind == 22) {
      ++it;
      continue;
    }
    if ((kind >= 2 && kind < 30) || (kind == 30 && sprites.size() > 90)) {
      SDL_DestroyTexture(it->second.t);
      it = sprites.erase(it);
    } else
      ++it;
  }
}
// Prewarm a single perimeter tile per shelter frame. Drawing can start at any
// point, including immediately after launch, without waiting for a warmup.
void warm_boundary(int district) {
  discard_map(district);
  for (int n : {0, 1}) {
    uint64_t id = (uint64_t(2) << 56) | (uint64_t(n) << 8) | district;
    if (!sprites.contains(id)) {
      sprites.emplace(id, make_art(2, 0, n, district));
      break;
    }
  }
}
void snap(const char *filename) {
  auto *pix = SDL_RenderReadPixels(renderer, nullptr);
  if (!pix)
    return;
  auto *s = SDL_ConvertSurface(pix, SDL_PIXELFORMAT_ARGB8888);
  auto *image = cairo_image_surface_create_for_data((unsigned char *)s->pixels, CAIRO_FORMAT_RGB24, s->w,
                                                    s->h, s->pitch);
  cairo_surface_write_to_png(image, filename);
  cairo_surface_destroy(image);
  SDL_DestroySurface(s);
  SDL_DestroySurface(pix);
}
void box(float x, float y, float w, float h, unsigned col, int a) {
  SDL_SetRenderDrawColor(renderer, col >> 16, col >> 8, col, a);
  SDL_FRect r{x, y, w, h};
  SDL_RenderFillRect(renderer, &r);
}
void seg(float x, float y, float u, float v, unsigned col, int a) {
  SDL_SetRenderDrawColor(renderer, col >> 16, col >> 8, col, a);
  SDL_RenderLine(renderer, x, y, u, v);
}
void txt(const char *msg, float x, float y, int size, unsigned col, int align, int font, float max_width) {
  const int px = round(size * textScale);
  string key = to_string(px * 4 + font) + "/" + msg;
  auto it = labels.find(key);
  if (it == labels.end()) {
    begin(1, 1);
    fontface(px, font);
    cairo_text_extents_t ext;
    cairo_text_extents(ctx, msg, &ext);
    cairo_destroy(ctx);
    cairo_surface_destroy(surface);
    int w = ceil(max(ext.x_advance, ext.width + ext.x_bearing));
    int units = font == 1 && px >= 16 ? stencil::measure(msg) : 0;
    if (units) {
      // Preserve layout constraints for long headings and narrow controls.
      int height = round(px * .72);
      w = min(int(round(units * height / 20.)), int(ceil(w * 1.08)));
      begin(w + 8, px * 2 + 4);
      stencil::draw(msg, 4, round(px * .92) - height / 2, w, height, 0xffffff);
    } else {
      begin(w + 8, px * 2 + 4);
      fontface(px, font);
      color(0xffffff);
      cairo_move_to(ctx, 4, round(px * 1.28));
      cairo_show_text(ctx, msg);
    }
    it = labels.emplace(key, finish(4, round(px * .92))).first;
  }
  auto t = it->second;
  if (max_width > 0)
    t.w = min(t.w, max_width * textScale + 8);
  SDL_SetTextureColorMod(t.t, col >> 16, col >> 8, col);
  SDL_FRect r{round(x * textScale - 4 - align * (t.w - 8) * .5f) / textScale,
              round(y * textScale - t.oy) / textScale, t.w / textScale, t.h / textScale};
  SDL_RenderTexture(renderer, t.t, nullptr, &r);
}
void image(int k, int v, int n, int skin, float x, float y, float z, float a, float rot) {

  // Keep full workbench textures separate from the much smaller stash icons.
  uint64_t id = (uint64_t(k) << 56) | (uint64_t(v) << 40) | (uint64_t(n) << 8) | skin;
  auto it = sprites.find(id);
  if (it == sprites.end()) {
    if (k == 1 || k == 30 || k == 32) {
      const int limit = k == 1 ? 1 : k == 30 ? 9 : 48;
      int count = 0;
      for (auto j = sprites.begin(); j != sprites.end();) {
        if (int(j->first >> 56) == k && ++count >= limit) {
          SDL_DestroyTexture(j->second.t);
          j = sprites.erase(j);
        } else
          ++j;
      }
    }
    it = sprites.emplace(id, make_art(k, v, n, skin)).first;
  }
  paint(it->second, x, y, z, a, rot);
}
}

// SDL requests bytes in our input format. Always queue whole stereo frames.
using FillAudio = void (*)(float *, size_t);
static SDL_AudioStream *playback = nullptr;
static FillAudio fill_samples = nullptr;
static void SDLCALL need_audio(void *, SDL_AudioStream *s, int bytes, int) {
  float out[1024];
  while (bytes > 0) {
    int frames = std::min(512, (bytes + 7) / 8);
    fill_samples(out, frames * 2);
    if (!SDL_PutAudioStreamData(s, out, frames * 8))
      break;
    bytes -= frames * 8;
  }
}
extern "C" bool open_sound(FillAudio mix, bool test) {
  if (test)
    SDL_SetHintWithPriority(SDL_HINT_AUDIO_DRIVER, "dummy", SDL_HINT_OVERRIDE);
  SDL_SetHint(SDL_HINT_AUDIO_DEVICE_SAMPLE_FRAMES, "512");
  if (!SDL_InitSubSystem(SDL_INIT_AUDIO)) {
    startup_stage("Audio driver unavailable");
    fprintf(stderr, "Cold Freight audio init failed: %s\n", SDL_GetError());
    return false;
  }
  fill_samples = mix;
  SDL_AudioSpec spec{SDL_AUDIO_F32, 2, 48000};
  playback = SDL_OpenAudioDeviceStream(SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK, &spec, need_audio, nullptr);
  if (!playback || !SDL_ResumeAudioStreamDevice(playback)) {
    startup_stage("Audio device unavailable");
    fprintf(stderr, "Cold Freight audio output failed: %s\n", SDL_GetError());
    if (playback)
      SDL_DestroyAudioStream(playback);
    playback = nullptr;
    SDL_QuitSubSystem(SDL_INIT_AUDIO);
    return false;
  }
  fprintf(stderr, "Cold Freight audio: %s, 48 kHz stereo mix\n", SDL_GetCurrentAudioDriver());
  startup_stage(SDL_GetCurrentAudioDriver());
  return true;
}
extern "C" void close_sound() {
  if (playback) {
    SDL_DestroyAudioStream(playback);
    playback = nullptr;
    SDL_QuitSubSystem(SDL_INIT_AUDIO);
  }
}
