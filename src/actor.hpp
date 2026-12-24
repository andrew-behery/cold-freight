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
  void limb(P a, P b, float rad, U c) {
    a = screen(a);
    b = screen(b);
    rad *= 2;
    P v = b - a;
    float l = 1.f / max(.0001f, v.x * v.x + v.y * v.y);
    int y0 = max(0, int(min(a.y, b.y) - rad)), y1 = min(H, int(max(a.y, b.y) + rad + 1));
    int x0 = max(0, int(min(a.x, b.x) - rad)), x1 = min(W, int(max(a.x, b.x) + rad + 1));
    for (int y = y0; y < y1; y++)
      for (int x = x0; x < x1; x++) {
        float t = clamp(((x - a.x) * v.x + (y - a.y) * v.y) * l, 0.f, 1.f);
        float dx = x - a.x - t * v.x, dy = y - a.y - t * v.y;
        float d = rad * rad - dx * dx - dy * dy;
        if (d <= 0)
          continue;
        float dz = sqrtf(d), z = a.z + t * v.z + dz;
        if (z < depth[y][x])
          continue;
        depth[y][x] = z;
        float light = (.32f * dz - .43f * dx - .72f * dy) / rad;
        float shade = .46f + .84f * max(0.f, light);
        if (rad > 6.f) {
          // Fabric folds perpendicular to each bone.
          shade *= .94f + ((int(t * 19 + dx * .16f) & 3) == 1 ? .09f : -.03f);
          shade += ((x * 13 + y * 23 + (x ^ y) * 7) & 15) * .0075f;
        }
        float edge = clamp((.52f - dz / rad) * 2.f, 0.f, 1.f);
        float l2 = max(0.f, light) * max(0.f, light);
        float spec = l2 * l2 * l2 * 28.f;
        auto f = [&](int shift, int rim) {
          return min(255, int(((c >> shift) & 255) * shade + spec + edge * rim));
        };
        pixels[y][x] = 0xff000000u | (f(16, 57) << 16) | (f(8, 58) << 8) | f(0, 57);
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
    for (int y = y0; y < y1; y++)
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
    const U parkas[] = {0x485c68, 0x988266, 0x857554, 0x787e63, 0x9f4631, 0x72543d};
    const U coat = parkas[id], rubber = 0x1b2023, flak = id == 0 ? 0x676349 : 0x494838;
    const float rush = id == 4, heavy = id == 5, hunter = id == 3;
    float run = s.sprint, low = s.crouch, move = s.motion;
    float breath = sin(s.time * 2.9f + id) * (.7f - s.focus * .56f);
    float lean = 2.2f + 3 * run + 5 * rush + 2 * low + s.focus - 1.8f * s.kick;
    float rise = 35.5f - low * 10 - 2 * run - 3 * rush + 2 * heavy - abs(sin(s.phase)) * move * 1.8f;
    float chest = rise + 18 + breath - low - 1.5f * rush;
    P pelvis = {0, 0, rise}, torso = {lean, 0, chest};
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
      P toe = P{j * 3 * (1 - move), j * (6 + heavy), 3 + lift} + travel * (reach * 45 * move);
      toe.y += (j * 5 + 3) * fall;
      toe.x += (j * 2 - 2) * fall;
      P hip = pelvis + P{0, j * 4, 0};
      P knee = (hip + toe) * .5f + P{3 + 6 * low + lift * .55f, j, 1};
      P boot = toe + P{5, 0, -1};
      plate(boot + P{-2, 0, -1}, 12, 7, 3, rubber);
      shadow({toe.x * upright + 31 * tilt, toe.y, 0}, 15, 7, 202);
      limb(toe + P{-2, 0, 1}, boot, 3.6, rubber);
      limb(toe + P{0, 0, 1}, knee, 4.3, body);
      limb(knee, hip, 5.3 + heavy, body);
      limb(toe, toe + P{0, 0, 5}, 4, rubber);
      orb(knee + P{3, 0, 0}, 3.8, rubber);
      limb(knee + P{3, 0, 0}, knee + P{4, 0, 3}, 2.9, flak);
      plate((knee + hip) * .5f + P{0, j * 4, 0}, 7, 4, 8, flak);
    }
    limb(pelvis, torso, 8 + heavy * 2, coat);
    limb(pelvis + P{0, -6, 1}, pelvis + P{0, 6, 1}, 4, rubber);
    limb(torso + P{-2, -7, -2}, torso + P{-2, 7, -2}, 6 + 2 * heavy, coat);
    float armor = s.gear % 10;
    if (armor > 0 || heavy)
      limb(torso + P{1, 0, -8}, torso, 8 + heavy * 2, flak);
    if (armor > 0 || heavy) {
      plate(torso + P{7, 0, -5}, 6, 15 + heavy * 5, 16, flak);
      for (int l = 0; l < 4; l++)
        plate(torso + P{10, 0, -l * 3.f}, 1, 16, 1.2, 0x39392f);
    }
    if (rush) {
      limb(torso + P{-1, -6, 3}, torso + P{3, 6, 3}, 3.6, rubber);
      plate(torso + P{-7, 0, -6}, 4, 12, 15, 0x363231);
      for (int i = 0; i < 3; i++)
        plate(torso + P{-10, 0, -i * 4.f}, 3, 10, 1.3, flak);
    }
    if (heavy) {
      plate(torso + P{-8, 0, -1}, 13, 27, 24, 0x524d40);
      plate(torso + P{0, 0, 4}, 15, 22, 6, 0x49473a);
    }
    // Backpack, side radio, shoulder straps and belt magazines.
    if (id != 4) {
      float pack = (s.gear >= 10 || hunter || heavy) ? 8 : 5;
      plate(torso + P{-10, 0, -6}, pack * 1.9f, pack * 2.2f, 19, flak);
      for (int i = 0; i < 3; i++)
        plate(torso + P{-11 - pack, 0, -9 + i * 4.f}, 3, pack * 2, 2, body);
      plate(torso + P{-11 - pack, 0, -3}, 2, 6, 3, id == 0 ? 0xcda36c : rubber);
      limb(torso + P{-9, 0, -9}, torso + P{-9, 0, 1}, pack, body);
      limb(torso + P{-10, -5, 2}, torso + P{-10, 5, 2}, pack * .65, flak);
      for (int j : {-1, 1}) {
        float y = j * 4.f;
        limb(torso + P{-11, y, -10}, torso + P{-11, y, 5}, 2.1, 0x5b5947);
        limb(torso + P{-9, y, 5}, torso + P{4, y, 4}, 1.7, 0x999477);
        limb(torso + P{5, y, 3}, torso + P{8, y, -11}, 1.6, 0x9a916b);
      }
      if (!id || id == 2 || heavy) {
        limb(torso + P{-10, 6, -4}, torso + P{-10, 6, 3}, 2, rubber);
        limb(torso + P{-10, 6, 3}, torso + P{-13, 6, 15}, .63, rubber);
      }
    }
    for (int j = -2; j <= 2; j++) {
      P p = torso + P{8 - abs(j) * 1.f, j * 3.7f, -11};
      limb(p, p + P{0, 0, 6}, 2, flak);
      orb(p + P{.6f, 0, 5}, 1.6, 0x8c8161);
    }
    // Weapon, stock at the shoulder, forearm planted on the handguard.
    float reload = sinf(s.reload * 3.141593f);
    bool shortGun = s.gun < 2;
    float barrel = shortGun ? 27 : s.gun == 7 || s.gun == 9 ? 48 : s.gun == 2 || s.gun == 6 ? 34 : 40;
    barrel += s.mods & 4 ? 7 : 0;
    float pitch = .05f * (1 - s.focus) + .27f * run - .14f * s.kick - .22f * reload;
    auto gun = [&](float x) {
      P raised = torso + P{x - 4 * s.kick - reload * 5, 3 - reload * 4, 1 + s.focus * 3 - x * pitch};
      P dropped = {-5, 16 + x * .17f, 58 - x};
      return raised * (1 - fall) + dropped * fall;
    };
    float trigger = shortGun ? 18 : 13;
    if (!shortGun) {
      plate(gun(16), 16, 6, 6, rubber);
      plate(gun(24), 10, 5, 4, s.gun == 4 ? 0x987a52 : ironColor());
      limb(gun(0), gun(11), 2.6, 0x343433);
      limb(gun(13), gun(26), 2.8, rubber);
      limb(gun(20), gun(31), 2.2, s.gun == 4 ? 0x856d48 : ironColor());
      limb(gun(18), gun(19) + P{1, 0, -8}, 2.1, rubber);
      limb(gun(16) + P{0, 0, 3}, gun(22) + P{0, 0, 3}, 1.5, ironColor());
      if ((s.mods & 3) || hunter)
        limb(gun(11) + P{0, 0, 5}, gun(20) + P{0, 0, 5}, 1.8, rubber);
    }
    tip = screen(gun(barrel));
    limb(gun(trigger), gun(barrel), 1.4, rubber);
    limb(gun(barrel - 4), gun(barrel), s.mods & 4 ? 2.3 : 1.8, 0x262929);
    if (shortGun)
      limb(gun(trigger), gun(26), 2.4, rubber);
    for (int j : {-1, 1}) {
      float y = j * (9.f + 4 * heavy);
      P sh = torso + P{j < 0 ? 3.f : -2.f, y, 0};
      P hand = gun(j > 0 ? trigger : shortGun ? 19 : 26) + P{0, j * 1.1f, -1.8f};
      if (j < 0)
        hand = hand * (1 - reload) + (torso + P{6, -5, -13}) * reload;
      if (j < 0)
        hand = hand * (1 - fall) + P{-5, -23, 32} * fall;
      P elbow = (sh + hand) * .5f + P{-1, y * .64f, -9 + s.focus * 4};
      limb(sh, elbow, 4.6 + heavy, coat);
      limb(elbow, hand, 3.8, coat);
      limb(hand, hand + P{-3, j * 1.f, -1}, 3.2, rubber);
      orb(sh, 5 + heavy * 2, heavy ? 0x424540 : coat);
      plate(sh + P{0, j * 3.f, 0}, 8, 3, 7, body);
      if (heavy) {
        plate(sh + P{0, j * 3.f, 1}, 12, 10, 12, 0x484940);
        plate(sh + P{0, j * 3.f, 6}, 10, 8, 3, 0x5d5c49);
        for (int i = 0; i < 3; i++)
          plate(sh + P{0, j * 8.f, i * 3.f - 2}, 10, 1, 1, 0x2a302b);
        plate(sh + P{6, j * 4.f, 1}, 2, 6, 2, 0xba8650);
        plate(sh + P{-6, j * 3.f, 1}, 2, 8, 2, 0x242724);
      }
      auto wrist = hand * .79f + elbow * .21f;
      limb(wrist, wrist * .81f + elbow * .19f, 4.2, rubber);
      orb(elbow, 4.3, body);
      if (!id)
        plate(sh + P{0, j * 5.f, 0}, 6, 1.2, 3, amber);
      if (id == 0 || id == 2 || heavy) {
        P band = sh + P{1, j * 4.1f, -.2f};
        limb(band, band + P{1, 0, -3}, 1.8, id == 0 ? amber : 0xb29264);
      }
    }
    P head = torso + P{2 + low, 0, 9 + heavy};
    plate(head + P{1, 0, -4}, 10, 10, 7, rubber);
    orb(head + P{-4, 0, -3}, id == 1 ? 8.f : 6.3f, body);
    orb(head, 6.2, rubber);
    if (hunter) {
      for (int j = 0; j < 22; j++) {
        float a = j * 2.4f;
        P p = head + P{cosf(a) * 9, sinf(a) * 11, -5};
        limb(p + P{0, 0, -5 - j % 5 * 1.f}, head + P{0, 0, 3}, 2, j % 2 ? 0x767557 : 0x454b37);
      }
      limb(head + P{0, -9, 4}, head + P{0, 9, 4}, 3, 0x787758);
    }
    if (id == 4) { // Lean, bare head wrap and trailing scarf.
      limb(head + P{-6, 0, -4}, head + P{-21, -4, -11 + sin(s.time * 8) * 2}, 2.1, red);
      orb(head + P{0, 0, 2}, 5.8, 0x4b3230);
      limb(head + P{3, -4, -2}, head + P{3, 4, -2}, 2.4, red);
    } else {
      U shell = id == 1 ? 0x976b40 : hunter ? 0x727454 : heavy ? 0x544d41 : id == 0 ? 0x60665f : 0x544f3f;
      orb(head + P{-1, 0, 3}, heavy ? 8.f : 6.7f, shell);
      for (int j : {-1, 1}) {
        orb(head + P{-1, j * 6.f, 0}, 2.7, ironColor());
        limb(head + P{1, j * 5.f, 4}, head + P{-4, j * 4.f, 6}, 1.2, body);
      }
      if (id != 1) {
        plate(head + P{6, 0, 5}, 4, 5, 5, rubber);
        plate(head + P{0, 0, 9}, 10, 6, 2, shell);
      }
      if (id == 1)
        limb(head + P{2, -5, 3}, head + P{2, 5, 3}, 2, 0x966443);
      if (heavy) {
        plate(head + P{7, 0, -2}, 5, 16, 10, 0x67685c);
        plate(head + P{9, 0, 2}, 3, 17, 5, rubber);
      }
    }
    limb(head + P{6, -4, 1}, head + P{6, 4, 1}, 2.6, rubber);
    limb(head + P{7, -4, 1}, head + P{7, 4, 1}, 1.9, id == 0 ? 0xff9b18 : heavy ? 0xee763c : 0x604433);
    if (!id)
      limb(head + P{7, -4, 2}, head + P{7, 1, 2}, .7, 0xffcd6b);
  }
  static U ironColor() { return 0x373b3c; }
};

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
  paint({cache.t, crew::W * .5f, crew::H * .5f, 66, 80}, s->x, s->y, s->scale, 1);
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
    paint({t, crew::W * .5f, crew::H * .5f, 66, 80}, s.x, s.y, s.scale, 1);
  }
  batch.clear();
  jobs.clear();
}

extern "C" void muzzle(size_t i, float *out) {
  const auto &tip = crew::pool.at(i).tip;
  out[0] = (tip.x - 132.f) * .5f;
  out[1] = (tip.y - 160.f) * .5f;
}
