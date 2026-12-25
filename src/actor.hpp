// Orthographic character rig. Local axes are forward, right and up. Every limb
// is depth tested in a tiny private buffer, so the hands can cross the chest.
#include <thread>
#include <mutex>
#include <condition_variable>
#include <atomic>
namespace crew {
struct P {
  float x, y, z;
  P operator+(P b) const { return {x + b.x, y + b.y, z + b.z}; }
  P operator-(P b) const { return {x - b.x, y - b.y, z - b.z}; }
  P operator*(float a) const { return {x * a, y * a, z * a}; }
};
struct Pose {
  float x, y, scale, angle, travel, phase, motion, sprint, crouch, focus, kick, reload, time, fall;
  int role, gun, gear, mods, ident;
};
static constexpr int W = 264, H = 236;
// Keep ground contacts and the muzzle in the same space at every camera scale.
static constexpr float costumeScale = 1.11f;
struct Buffer {
  U pixels[H][W];
};
static thread_local float depth[H][W];
struct Cached {
  SDL_Texture *t = nullptr;
  Pose last{};
  P tip{};
  int tick = -1;
};
static vector<Cached> pool;
static size_t slot;
struct Rig {
  float cs, sn;
  U (&pixels)[H][W];
  // The weapon and the angled pose need a generous canvas, but most scanlines
  // contain only a narrow slice of the figure. Limit the lighting pass to it.
  struct Span {
    int lo = W, hi = 0;
    void include(int x0, int x1) {
      lo = min(lo, x0);
      hi = max(hi, x1);
    }
  } spans[H]{};
  P tip{};
  float fall = 0, tilt = 0, upright = 1;
  P screen(P p) const {
    // Tip over the hips, lower the pack to the floor, then let the limbs settle.
    if (fall > 0)
      p = {p.x * upright - (p.z - 34) * tilt, p.y,
           p.z * upright + (9 + p.x * .76f) * tilt - 8 * fall * (1 - fall)};
    float dy = sn * p.x + cs * p.y;
    return {132 + 2 * (cs * p.x - sn * p.y), 160 + 2 * (dy * .594f - p.z * .805f),
            2 * (dy * .805f + p.z * .594f)};
  }
  // A swept, tapered capsule. Solve for the frontmost point along the bone in
  // camera space. A flat screen-space stroke makes foreshortened limbs vanish
  // into their sleeves, especially in the rear three-quarter view.
  void limb(P a, P b, float rad, U c, float endRadius = 0) {
    a = screen(a);
    b = screen(b);
    float dr = endRadius ? 2 * (endRadius - rad) : 0;
    rad *= 2;
    P v = b - a;
    float R = max(rad, rad + dr);
    float d2 = v.x * v.x + v.y * v.y;
    float inv = 1.f / max(.0001f, d2);
    float slope = v.z * sqrtf(inv / max(.001f, d2 + v.z * v.z));
    int y0 = max(0, int(min(a.y, b.y) - R)), y1 = min(H, int(max(a.y, b.y) + R + 1));
    int x0 = max(0, int(min(a.x, b.x) - R)), x1 = min(W, int(max(a.x, b.x) + R + 1));
    const float cr = (c >> 16) & 255, cg = (c >> 8) & 255, cb = c & 255;
    float front = max(a.z, b.z) + R;
    for (int y = y0; y < y1; y++) {
      spans[y].include(x0, x1);
      for (int x = x0; x < x1; x++) {
        if (depth[y][x] > front)
          continue;
        float u = x - a.x, w = y - a.y;
        float t = (u * v.x + w * v.y) * inv;
        float dx = u - t * v.x, dy = w - t * v.y;
        float radius = rad + dr * clamp(t, 0.f, 1.f);
        float d = radius * radius - dx * dx - dy * dy;
        if (d <= 0)
          continue;
        if (d2 > .0001f) {
          t = clamp(t + sqrtf(d) * slope, 0.f, 1.f);
          dx = u - t * v.x;
          dy = w - t * v.y;
          radius = rad + dr * t;
          d = radius * radius - dx * dx - dy * dy;
          if (d <= 0)
            continue;
        } else {
          t = v.z > 0 ? 1.f : 0.f;
        }
        float dz = sqrtf(d), z = a.z + t * v.z + dz;
        if (z < depth[y][x])
          continue;
        depth[y][x] = z;
        float n = 1.f / radius;
        float key = max(0.f, (.44f * dz - .49f * dx - .75f * dy) * n);
        float rim = max(0.f, (.84f * dx - .5f * dy - .14f * dz) * n);
        rim *= rim;
        float shine = key * key;
        shine *= shine;
        float cloth = radius >= 6.5f ? 1.f : 0.f;
        float shade = .42f + key * .98f;
        if (cloth) {
          // Seams and broken folds follow the limb instead of the world grid.
          int seam = int(t * 22 + (dx * v.y - dy * v.x) * .013f + 64) % 6;
          shade += (seam == 1 ? .09f : seam == 2 ? -.14f : 0.f);
          shade += (((x * 13 + y * 23 + (x ^ y) * 7) & 15) - 7) * .009f;
        }
        float spec = shine * shine * (33.f - 18.f * cloth);
        float edge = rim * rim * (110.f - 26.f * cloth);
        pixels[y][x] = 0xff000000u | (min(255, int(cr * shade + spec + edge)) << 16) |
          (min(255, int(cg * shade + spec * 1.15f + edge * .78f)) << 8) |
          min(255, int(cb * shade + spec * 1.3f + edge * .51f));
      }
    }
  }
  // Flat webbing, cuffs and hard ceramic plates need visible planes even at 1x.
  void plane(P a, P i, P j, U c) {
    auto b = screen(a + i), e = screen(a + j);
    a = screen(a);
    i = b - a;
    j = e - a;
    const float det = i.x * j.y - i.y * j.x;
    if (fabsf(det) < .1f)
      return;
    float inv = 1 / det;
    int x0 = max(0, int(a.x + min(0.f, i.x) + min(0.f, j.x))),
        x1 = min(W, int(a.x + max(0.f, i.x) + max(0.f, j.x)) + 1);
    int y0 = max(0, int(a.y + min(0.f, i.y) + min(0.f, j.y))),
        y1 = min(H, int(a.y + max(0.f, i.y) + max(0.f, j.y)) + 1);
    for (int y = y0; y < y1; y++) {
      spans[y].include(x0, x1);
      for (int x = x0; x < x1; x++) {
        float u = ((x - a.x) * j.y - (y - a.y) * j.x) * inv, v = ((y - a.y) * i.x - (x - a.x) * i.y) * inv;
        if (u < 0 || v < 0 || u > 1 || v > 1)
          continue;
        float z = a.z + i.z * u + j.z * v;
        if (z >= depth[y][x]) {
          pixels[y][x] = 0xff000000 | c;
          depth[y][x] = z;
        }
      }
    }
  }
  void plate(P p, float x, float y, float z, U c) {
    p = p - P{x / 2, y / 2, z / 2};
    P X{x, 0, 0}, Y{0, y, 0}, Z{0, 0, z};
    plane(sn > 0 ? p + X : p, Y, Z, blend(c, ink, .33));
    plane(cs > 0 ? p + Y : p, X, Z, blend(c, ink, .14));
    plane(p + Z, X, Y, blend(c, ice, .19));
  }
  void orb(P p, float rad, U c) { limb(p, p, rad, c); }
  void shadow(P p, float w, float h, int alpha) {
    // Contact shadows sit on the ground even as the actor rotates.
    p = {132 + 2 * (cs * p.x - sn * p.y), 160 + 1.188f * (sn * p.x + cs * p.y), 0};
    for (int j = max(0, int(p.y - h)); j < min(H, int(p.y + h)); j++)
      for (int i = max(0, int(p.x - w)); i < min(W, int(p.x + w)); i++) {
        float x = (i - p.x) / w, y = (j - p.y) / h;
        int a = int(alpha * (1 - x * x - y * y));
        if (a > int(pixels[j][i] >> 24))
          pixels[j][i] = (U(a) << 24) | 0x081019;
      }
  }
  void draw(const Pose &s) {
    const int id = s.role;
    if (s.fall > 0) {
      fall = s.fall;
      tilt = sinf(fall * 1.57079633f);
      upright = cosf(fall * 1.57079633f);
      for (int j = -3; j <= 3; j++)
        shadow({j * 10.f * tilt, 0, 0}, j > 0 ? 26 : 38, j > 0 ? 14 : 22, int(198 * tilt));
    }
    const U parkas[] = {0x344b5b, 0x856243, 0x8c805f, 0x687250, 0x913425, 0x474c51};
    const U coat = parkas[id], rubber = 0x10171b, flak = id == 0 ? 0x676349 : 0x494838;
    const float rush = id == 4, heavy = id == 5, hunter = id == 3;
    float run = s.sprint, low = s.crouch, move = s.motion;
    float breath = sin(s.time * 2.9f + id) * (.7f - s.focus * .56f);
    float lean = 3.4f + 3 * run + 5 * rush + 2 * low + s.focus - 1.8f * s.kick;
    float rise = 36.5f - low * 10 - 2 * run - 3 * rush + 2 * heavy - abs(sin(s.phase)) * move * 1.8f;
    float chest = rise + 18 + breath - low - 1.5f * rush;
    P pelvis = {0, 0, rise}, torso = {lean, 1.25f * move * cosf(s.phase), chest};
    const float yaw = s.travel - s.angle;
    P travel = {cosf(yaw), sinf(yaw), 0};
    auto body = blend(coat, ink, .4);
    shadow({0, 0, 0}, 47, 18, 190);
    shadow({cs * 10 + sn * 6, cs * 6 - sn * 10, 0}, 50, 18, 95);
    for (int side : {-1, 1}) {
      float j = side;
      float f = fmodf(s.phase / 6.283185f + (side > 0 ? .5f : 0.f), 1.f);
      // Fixed stance foot for half a stride, smooth return above the ground.
      float reach = f < .5f ? .25f - f : -.25f + .25f * (1 - cosf((f - .5f) * 6.283185f));
      float lift = f < .5f ? 0.f : sinf((f - .5f) * 6.283185f) * move * (6 + 5 * run);
      P toe = P{-j * 5 * (1 - move), j * (7 + heavy), 3 + lift} + travel * (reach * 45 * move);
      toe.y += (j * 5 + 3) * fall;
      toe.x += (j * 2 - 2) * fall;
      P hip = pelvis + P{0, j * 4, 0};
      P knee = (hip + toe) * .5f + P{4.5f + 6 * low + lift * .55f, j, 1};
      P boot = toe + P{5, 0, -1};
      plate(boot + P{-2, 0, -1}, 12, 7, 3, rubber);
      shadow({toe.x * upright + 31 * tilt, toe.y, 0}, 15, 7, 202);
      limb(toe + P{-2, 0, 1}, boot, 3.6, rubber);
      limb(toe + P{0, 0, 1}, knee, 3.65, body, 4.85);
      limb(knee, hip, 4.7 + heavy, body, 6.1 + heavy);
      limb(toe, toe + P{0, 0, 5}, 4, rubber);
      orb(knee + P{3, 0, 0}, 3.8, rubber);
      limb(knee + P{3, 0, 0}, knee + P{4, 0, 3}, 2.9, flak);
      plate((knee + hip) * .5f + P{0, j * 4, 0}, 7, 4, 8, flak);
      P strap = knee * .69f + hip * .31f;
      limb(strap, strap + P{0, 0, 1}, 5.3 + heavy, rubber);
      limb(boot + P{.5, -2, 1.5}, boot + P{.5, 2, 1.5}, 1.3, 0x373e40);
    }
    limb(pelvis, torso, 8.6 + heavy, coat, 10.4 + heavy);
    limb(pelvis + P{0, -6, 1}, pelvis + P{0, 6, 1}, 4, rubber);
    limb(torso + P{-2, -7, -2}, torso + P{-2, 7, -2}, 6 + 2 * heavy, coat);
    loadout(torso, s);
    // Weapon, stock at the shoulder, forearm planted on the handguard.
    float reload = sinf(s.reload * 3.141593f);
    bool shortGun = s.gun < 2;
    float barrel = shortGun ? 27 : s.gun == 7 || s.gun == 9 ? 48 : s.gun == 2 || s.gun == 6 ? 34 : 40;
    barrel += s.mods & 4 ? 7 : 0;
    float pitch = .12f * (1 - s.focus) + .23f * run - .14f * s.kick - .22f * reload;
    auto gun = [&](float x) {
      P raised = torso + P{x - 4 * s.kick - reload * 5, 3 - reload * 4, 1 + s.focus * 3 - x * pitch};
      P dropped = {-5, 16 + x * .17f, 58 - x};
      return raised * (1 - fall) + dropped * fall;
    };
    float trigger = shortGun ? 18 : 13;
    if (!shortGun) {
      plate(gun(16), 16, 6, 6, rubber);
      plate(gun(24), 10, 5, 4, s.gun == 4 ? 0xa07c51 : ironColor());
      limb(gun(0), gun(11), 2.6, 0x343433);
      limb(gun(13), gun(26), 2.8, rubber);
      limb(gun(20), gun(31), 2.2, s.gun == 4 ? 0x856d48 : ironColor());
      limb(gun(18), gun(19) + P{1, 0, -8}, 2.1, rubber);
      limb(gun(16) + P{0, 0, 3}, gun(22) + P{0, 0, 3}, 1.5, ironColor());
      U furniture = s.gun == 5 || s.gun == 7 ? 0x896043 : 0x686f70;
      limb(gun(4) + P{0, 0, -2}, gun(12), 2.85, furniture, 1.3);
      limb(gun(10) + P{0, 0, 3}, gun(27) + P{0, 0, 3}, .85, 0x818482);
      for (int i = 22; i <= 30; i += 3)
        limb(gun(i) + P{0, -2, 2}, gun(i) + P{0, 2, 2}, .8, rubber);
      if ((s.mods & 2) || hunter) {
        limb(gun(10) + P{0, 0, 5}, gun(23) + P{0, 0, 5}, 1.95, rubber);
        limb(gun(19) + P{0, 0, 5}, gun(23) + P{0, 0, 5}, 2.55, ironColor());
        orb(gun(24) + P{0, 0, 5}, 1.95, 0x336568);
      } else if (s.mods & 1) {
        plate(gun(16) + P{0, 0, 5}, 4, 5, 4.4, rubber);
        plate(gun(18) + P{0, 0, 5}, .75, 3.2, 2.8, 0xb54829);
      }
      if (s.mods & 16)
        limb(gun(24), gun(24) + P{0, 0, -8}, 1.7, rubber);
      if (s.gun == 8)
        plate(gun(19) + P{0, 0, -5}, 8, 9, 9, flak);
    }
    tip = screen(gun(barrel));
    limb(gun(trigger), gun(barrel), 1.4, rubber);
    limb(gun(barrel - (s.mods & 4 ? 10 : 4)), gun(barrel), s.mods & 4 ? 2.3 : 1.8, 0x262929);
    if (shortGun)
      limb(gun(trigger), gun(26), 2.4, rubber);
    for (int j : {-1, 1}) {
      float y = j * (10.f + 3 * heavy);
      P sh = torso + P{j < 0 ? 3.f : -2.f, y, 0};
      P hand = gun(j > 0 ? trigger : shortGun ? 19 : 26) + P{0, j * 1.1f, -1.8f};
      if (j < 0)
        hand = hand * (1 - reload) + (torso + P{6, -5, -13}) * reload;
      if (j < 0)
        hand = hand * (1 - fall) + P{-5, -23, 32} * fall;
      P elbow = (sh + hand) * .5f + P{-1, y * .64f, -9 + s.focus * 4};
      limb(sh, elbow, 5.8 + heavy, coat, 4.25 + heavy);
      limb(elbow, hand, 4.85, coat, 3.25);
      limb(hand, hand + P{-3, j * 1.f, -1}, 3.2, rubber);
      orb(sh, 5 + heavy * 2, heavy ? 0x424540 : coat);
      plate(sh + P{0, j * 3.f, 0}, 8, 3, 7, body);
      if (heavy) {
        limb(sh + P{-2, j * 2.f, 1}, sh + P{2, j * 3.f, 1}, 7.3, 0x505c5d, 6.6);
        plate(sh + P{0, j * 3.f, 6}, 8, 7, 3, 0x7e847e);
        for (int i = 0; i < 3; i++)
          plate(sh + P{0, j * 8.f, i * 3.f - 2}, 10, 1, 1, 0x2a302b);
        plate(sh + P{6, j * 4.f, 1}, 2, 6, 2, 0xba8650);
        plate(sh + P{-6, j * 3.f, 1}, 2, 8, 2, 0x242724);
      }
      auto wrist = hand * .79f + elbow * .21f;
      limb(wrist, wrist * .81f + elbow * .19f, 4.2, rubber);
      orb(elbow, 4.3, body);
      limb(elbow, elbow * .82f + hand * .18f, 4.95, rubber, 4.55);
      P cuff = wrist * .8f + elbow * .2f;
      limb(cuff, cuff + P{0, 0, 2}, 3.5, id == 0 ? 0x484c4a : body);
      if (id == 0 || id == 2 || heavy) {
        U tape = id == 0 ? 0xf5a334 : heavy ? 0xc3974d : 0xd7c596;
        P sleeve = sh * .74f + elbow * .26f;
        limb(sleeve, sleeve * .8f + elbow * .2f, 5.7 + heavy, tape);
        plate(sh + P{0, j * 4.9f, 1}, 7, 2, 6, rubber);
        plate(sh + P{0, j * 6.f, 1}, 5, 1, 2, tape);
        if (heavy)
          plate(sh + P{0, j * 4.f, 7.6}, 3, 8, 1, tape);
      }
    }
    headgear(torso + P{3 + low, -.8f, 10.2f + heavy}, s);
  }
  void headgear(P head, const Pose &s);
  void loadout(P torso, const Pose &s);
  void finishLight();
  static U ironColor() { return 0x373b3c; }
};

#include "crew_kit.hpp"

// Batch visible actors. Only CPU work is parallel. SDL resources and draw
// ordering remain on the game thread. Idle workers sleep between batches.
struct Task {
  Pose pose;
  size_t index;
  bool dirty;
};
static vector<Task> batch;
static vector<size_t> jobs;
static vector<Buffer> buffers;
static atomic<size_t> nextJob;
static P raster(const Pose &s, Buffer &buffer) {
  auto &pixels = buffer.pixels;
  for (auto &line : pixels)
    fill(std::begin(line), std::end(line), 0u);
  for (auto &line : depth)
    fill(std::begin(line), std::end(line), -300.f);
  float a = s.angle + .785398163f;
  Rig rig{cosf(a), sinf(a), pixels};
  rig.draw(s);
  rig.finishLight();
  return rig.tip;
}
static void bake() {
  for (;;) {
    auto i = nextJob.fetch_add(1, std::memory_order_relaxed);
    if (i >= jobs.size())
      break;
    auto &s = batch[jobs[i]].pose;
    pool[batch[jobs[i]].index].tip = raster(s, buffers[i]);
  }
}
class Bakers {
  std::mutex mutex;
  condition_variable ready, finished;
  int working = 0;
  unsigned cycle = 0;
  bool quit = false;
  vector<thread> threads;
  void worker() {
    unsigned seen = 0;
    unique_lock lock(mutex);
    while (true) {
      ready.wait(lock, [&] { return quit || cycle != seen; });
      if (quit)
        return;
      seen = cycle;
      lock.unlock();
      bake();
      lock.lock();
      if (--working == 0)
        finished.notify_one();
    }
  }

public:
  Bakers() {
    unsigned n = thread::hardware_concurrency();
    for (int i = 0; i < (n >= 4 ? 2 : n >= 2 ? 1 : 0); i++)
      threads.emplace_back(&Bakers::worker, this);
  }
  void run() {
    nextJob = 0;
    if (jobs.size() < 2 || threads.empty()) {
      bake();
      return;
    }
    unique_lock lock(mutex);
    working = threads.size();
    cycle++;
    lock.unlock();
    ready.notify_all();
    bake();
    lock.lock();
    finished.wait(lock, [&] { return !working; });
  }
  ~Bakers() {
    {
      lock_guard lock(mutex);
      quit = true;
    }
    ready.notify_all();
    for (auto &t : threads)
      t.join();
  }
};
} // namespace crew
// Corpse textures are drawn inline at their floor depth. They never enter
// the active muzzle table, and settle into the cache after the fall.
extern "C" void fallen(const crew::Pose *s) {
  using namespace crew;
  static Cached bodies[32];
  static Buffer surface;
  auto &cache = bodies[unsigned(s->ident) % 32];
  auto &p = cache.last;
  if (!cache.t) {
    cache.t = SDL_CreateTexture(renderer, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, crew::W,
                                crew::H);
    SDL_SetTextureBlendMode(cache.t, SDL_BLENDMODE_BLEND);
  }
  if (p.role != s->role || p.angle != s->angle || p.gun != s->gun || p.mods != s->mods ||
      p.gear != s->gear || p.fall != s->fall || p.time != s->time) {
    p = *s;
    raster(p, surface);
    SDL_UpdateTexture(cache.t, nullptr, surface.pixels, crew::W * 4);
  }
  paint({cache.t, crew::W * .5f, crew::H * .5f, 66, 80}, s->x, s->y, s->scale * costumeScale, 1);
}

extern "C" void actor(const crew::Pose *s) {
  using namespace crew;
  // No quantization of input or screen positions. Enemies stagger pose baking
  // at 40 Hz. A weapon change, shot or quick turn interrupts the animation cache.
  size_t i = s->ident < 0 ? 41 + slot++ : s->ident;
  if (i >= pool.size())
    pool.resize(i + 1);
  auto &cached = pool[i];
  auto *&t = cached.t;
  if (!t) {
    t = SDL_CreateTexture(renderer, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, crew::W,
                          crew::H);
    SDL_SetTextureBlendMode(t, SDL_BLENDMODE_BLEND);
  }
  auto &p = cached.last;
  int tick = int(s->time * 40 + s->ident * .618f);
  bool dirty = s->ident <= 0 || cached.tick != tick || p.role != s->role || p.gun != s->gun ||
               p.mods != s->mods || p.gear != s->gear || s->kick > p.kick + .1f ||
               fabsf(s->angle - p.angle) > .08f || fabsf(s->phase - p.phase) > .65f;
  if (dirty) {
    cached.tick = tick;
    p = *s;
    jobs.push_back(batch.size());
  }
  batch.push_back({*s, i, dirty});
}
extern "C" void submit_actors() {
  using namespace crew;
  static Bakers workers;
  if (buffers.size() < jobs.size())
    buffers.resize(jobs.size());
  workers.run();
  int i = 0;
  for (auto &item : batch) {
    auto &s = item.pose;
    auto *t = pool[item.index].t;
    if (item.dirty)
      SDL_UpdateTexture(t, nullptr, buffers[i++].pixels, crew::W * 4);
    paint({t, crew::W * .5f, crew::H * .5f, 66, 80}, s.x, s.y, s.scale * costumeScale, 1);
  }
  batch.clear();
  jobs.clear();
}

extern "C" void muzzle(size_t i, float *out) {
  const auto &tip = crew::pool.at(i).tip;
  out[0] = (tip.x - 132.f) * .5f * crew::costumeScale;
  out[1] = (tip.y - 160.f) * .5f * crew::costumeScale;
}
