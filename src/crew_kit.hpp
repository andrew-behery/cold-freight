// The camera sees the crown and nape as often as the face. Carry the colour
// breaks and identifying hardware all the way around each character.
void Rig::headgear(P h, const Pose &s) {
  const int role = s.role;
  const U black = 0x0e1417, gunmetal = 0x313d41, bone = 0xd5ceb0;
  const float t = s.time;
  limb(h + P{-2, 0, -6}, h + P{2, 0, 1}, 6.9, black, 6.3);
  auto glass = [&](float x, float z, float width, U tint, U glint) {
    P p = h + P{x, 0, z};
    limb(p - P{0, width, 0}, p + P{0, width, 0}, 2.85, black);
    for (float j : {-1.f, 1.f}) {
      P end = p + P{.25f, width * j, .65f};
      limb(p + P{1.7f, 0, -.35f}, end, 1.8, tint, 2.15);
      limb(p + P{3.05f, j, .55f}, end + P{1.3f, 0, .95f}, .68, glint);
    }
  };
  auto headset = [&](U col) {
    for (float j : {-1.f, 1.f}) {
      P ear = h + P{-1, j * 6.8f, 0};
      limb(ear - P{0, 0, 2}, ear + P{0, 0, 2}, 2.75, black);
      plate(ear + P{0, j * 1.6f, .5f}, 4, 2.8, 6, col);
      limb(ear + P{1, j * 1.4f, 1}, ear + P{4, 0, 4}, .7, 0x919691);
    }
  };
  auto skull = [&](U color) {
    // Split bone face guard. Deep louvres leave a dark break below the eyes.
    for (float j : {-1.f, 1.f}) {
      limb(h + P{5, j * 5, -1}, h + P{8, j * 2, -3}, 1.85, color, 1.15);
      limb(h + P{7, j * 3.7f, -2}, h + P{7, j * 1.9f, -5.8f}, 1.1, color);
      limb(h + P{6, j * 5, 3}, h + P{8, j, 1.5f}, 1.5, color);
      limb(h + P{9, j, -3.3f}, h + P{8, j, -6}, .76, color);
    }
    limb(h + P{8, 0, 1}, h + P{8, 0, -1}, 1.18, color);
  };
  if (role == 0 || role == 2) {
    const bool player = role == 0;
    U shell = player ? 0x415261 : 0x80785b;
    headset(player ? 0x536166 : 0x6e6953);
    orb(h + P{-1.3, 0, 2.55}, 7.65, shell);
    limb(h + P{-3, -5, 3}, h + P{-3, 5, 3}, 3.5, shell);
    plate(h + P{-7.8, 0, 3}, 3.5, 9.5, 5, black);
    for (float j : {-1.f, 1.f}) {
      limb(h + P{-6, j * 5, 3}, h + P{4, j * 5.8f, 4}, 1.6, black);
      limb(h + P{-6, j * 4, 6.75}, h + P{2, j * 4, 8.4}, 1, gunmetal);
      limb(h + P{-7, j * 3, 7}, h + P{2, j * 3, 9.5}, .65, player ? 0xb3bfbb : 0x3f422d);
      plate(h + P{-9.5f, j * 2.2f, 4}, 1.3, 2.3, 2.4, player ? amber : bone);
    }
    plate(h + P{5, 0, 6}, 5, 6.4, 5, black);
    if (player) {
      // Raised binocular mount straddles the brow. Leave room for the amber lens.
      glass(7.9, 1.7, 5.6, 0xff8705, 0xffe8a2);
      limb(h + P{7, -4, 6}, h + P{7, 4, 6}, 1.35, 0x626d71);
      for (float j : {-1.f, 1.f}) {
        P lens = h + P{6.7f, j * 3.9f, 7.75f};
        limb(lens, lens + P{-2, 0, 4}, 2.4, black);
        orb(lens + P{-2, 0, 4}, 1.85, 0x738588);
        orb(lens + P{-2, 0, 5}, 1.46, 0x0b2427);
        orb(lens + P{-2, 0, 6}, .85, 0x95dfdd);
        limb(h + P{6, j * 4.4f, -1}, h + P{8, j * 1.4f, -4.5f}, 1.4, 0x596977);
      }
      plate(h + P{8, 0, -3.45}, 3, 4, 3.5, black);
    } else {
      // Rifleman wears a respirator and a pair of blue smoked lenses.
      for (float j : {-1.f, 1.f}) {
        P p = h + P{6.6f, j * 3.45f, 1.2f};
        orb(p, 3.15, black);
        orb(p + P{1.7, 0, .5}, 2.2, 0x688f9d);
        orb(p + P{2.8, -.4, 1.55}, 1, ice);
        limb(p + P{-1, j, -4}, p + P{2, j, -5}, 2.5, black);
      }
      limb(h + P{8, 0, -1}, h + P{8, 0, -4}, 2.7, 0x5d6253);
      plate(h + P{.5, 0, 9.9}, 6, 4.1, 1, 0xc9b588);
    }
  } else if (role == 1) {
    // Stray. Ragged shearling hood, rust knit cap and salvage goggles.
    for (int i = 0; i <= 12; ++i) {
      float a = i * .339f + 1.11f;
      limb(h + P{9 * cosf(a), 9 * sinf(a), -5}, h + P{8 * cosf(a), 8 * sinf(a), -1},
           3 + (i % 3) * .4, i % 2 ? 0xb39466 : 0xd0b787, 2.1);
    }
    orb(h + P{-2, 0, 3}, 7.1, 0x914127);
    limb(h + P{-5, 0, 5}, h + P{-2, 0, 8}, 4, 0x974627, 2.3);
    for (float j : {-1.f, 1.f}) {
      limb(h + P{-5, j * 5, 2}, h + P{4, j * 5.5f, 3}, 1.85, 0xc2602d);
      orb(h + P{6, j * 3, 1}, 3.1, 0x151c1b);
      orb(h + P{7.6f, j * 3, 1.4f}, 1.85, 0x97b8aa);
    }
    limb(h + P{6, -4, -3}, h + P{6, 4, -3}, 2.55, 0x775333);
  } else if (role == 3) {
    // Hunter. Asymmetric winter scrim, bone guard and a long hood.
    const U scraps[] = {0x929679, 0x555e47, 0xb5b496, 0x626c50, 0x343e31};
    orb(h + P{-3, 0, 2}, 8.9, scraps[1]);
    limb(h + P{-4, 0, 6}, h + P{-13, 0, -1}, 4.8, scraps[3], 2);
    for (int i = 0; i < 31; ++i) {
      float a = .85f + i * .151f, x = cosf(a), y = sinf(a);
      float strip = sinf(i * 4.9f);
      P top = h + P{x * 5 - 2, y * 6, 6.7f + strip};
      P hem = h + P{x * (16 + strip * 3) - 5, y * (14 + strip * 4), -7.f - i % 9};
      P fold = h + P{x * 10 - 3, y * 10 + strip * 2, 1.f + i % 4};
      limb(top, fold, 1.15, scraps[i % 5], 1.6);
      limb(fold, hem, 1.9, scraps[i % 5], .45);
    }
    limb(h + P{-5, 0, 6}, h + P{2, 0, 6}, 4.7, 0x555b3e, 3.8);
    limb(h + P{-3, -6, 7}, h + P{-6, 5, 7}, 1.1, 0x434934);
    limb(h + P{4, -5, 5}, h + P{4, 5, 5}, 2.65, scraps[0]);
    skull(bone);
  } else if (role == 4) {
    // Rusher. A rigid split mask with a soft, two-tailed signal scarf.
    orb(h + P{-2, 0, 2}, 7, 0x282727);
    skull(0xece2c6);
    limb(h + P{5, -3, 4.7}, h + P{5, 3, 4.7}, 2, 0xe2d8bd);
    for (float j : {-1.f, 1.f}) {
      limb(h + P{-7, j * 3, -2}, h + P{4, j * 5.6f, 3}, 1.6, 0xb63622);
      limb(h + P{3, j * 2.3f, 6.6}, h + P{6, j * 2.6f, 4.6}, 1.9, 0xcbbea0);
      float wind = sinf(t * 8 + j) * 2.4f;
      P fold = h + P{-15, j * 5 + wind, -4 + wind};
      limb(h + P{-5, 0, -3}, fold, 2.6, 0xd13d23, 2.25);
      limb(fold, fold + P{-8 - j * 3, wind + j * 3, -9 + s.sprint * 6}, 2.4, 0x96231b, 1.25);
    }
    limb(h + P{-4, -6, -6}, h + P{-4, 6, -6}, 3.6, 0x982316);
  } else {
    // Warden. Brushed blast shield, deep vision slit and offset warning stripe.
    orb(h + P{-1, 0, 2}, 9.35, 0x727b79);
    for (float j : {-1.f, 1.f}) {
      plate(h + P{-1, j * 8.2f, -.6f}, 14, 3.6, 11, 0x424e52);
      limb(h + P{-7, j * 6, 5}, h + P{4, j * 6, 7}, 1.25, 0x273138);
      orb(h + P{4, j * 10, .5}, 1.75, 0xa1a698);
      plate(h + P{7, j * 6, -1}, 4.8, 5, 14, 0x7b827e);
    }
    limb(h + P{-9, -2, 6.8}, h + P{-5, -2, 10.4}, 1.5, 0xe2ad56);
    limb(h + P{-5, -2, 10.4}, h + P{1, -2, 11.1}, 1.5, 0xe2ad56);
    limb(h + P{1, -2, 11.1}, h + P{6, -2, 8.5}, 1.5, 0xe2ad56);
    plate(h + P{-9, 0, 1}, 3.4, 13, 9, 0x353e41);
    plate(h + P{-11, -2, 1}, 1.2, 3.8, 8, 0xdf9d4c);
    plate(h + P{8, 0, -.5}, 5, 12, 16, 0xa5aca3);
    plate(h + P{10, 0, 1.9}, 3, 16, 5.75, black);
    plate(h + P{11.6, 0, 2}, 1.5, 11, 1.45, 0xf08236);
    plate(h + P{10.5, 0, 5.4}, 2, 15, 1, 0xd0d1bc);
    for (int i = -2; i <= 2; i++)
      plate(h + P{10.5f, i * 2.f, -4.5f}, 1, 1, 4, black);
  }
}

void Rig::loadout(P p, const Pose &s) {
  const int id = s.role;
  const U webbing[] = {0x575b4d, 0x78523c, 0x605a40, 0x586044, 0x44403a, 0x414e51};
  U cloth = webbing[id], edge = blend(cloth, ice, .35), dark = 0x181e20;
  bool heavy = id == 5;
  int armor = id == 1 ? 0 : s.gear % 10;
  if (armor) {
    plate(p + P{6, 0, -5}, 7, 15 + 2 * armor, 16, cloth);
    for (int i = 0; i < 3; ++i)
      plate(p + P{10, 0, 1.f - 3 * i}, 1.5, 15, 1.3, dark);
    if (armor == 3)
      limb(p + P{0, -9, 4}, p + P{0, 9, 4}, 4.45, cloth);
  }
  for (float j : {-1.f, 1.f}) {
    P strap = p + P{0, j * 7, 5};
    limb(strap - P{8, 0, 0}, strap + P{6, 0, 0}, 2.2, edge);
    limb(strap + P{6, 0, 0}, p + P{9.5f, j * 7, -11}, 1.95, edge);
    plate(p + P{10, j * 7, -.5}, 3, 4, 4.5, dark);
    plate(p + P{11.5f, j * 7, 0}, 1, 3, 1.4, edge);
    plate(p + P{0, j * 10, -15}, 6, 5, 8, cloth);
  }
  for (int i = -1; i <= 1; ++i) {
    P mag = p + P{9.5f - abs(i), i * 5.4f, -10};
    plate(mag, 5.5, 4.7, 8, cloth);
    plate(mag + P{.8, 0, 5}, 4, 4.4, 4, dark);
    limb(mag + P{3, 0, -1}, mag + P{3, 0, 4}, .95, edge);
  }
  if (id == 4) {
    // Compact rear rig leaves the scarf and cross-body webbing exposed.
    plate(p + P{-7, 0, -6}, 5, 14, 16, dark);
    for (float j : {-1.f, 1.f})
      limb(p + P{-10, j * 7, -12}, p + P{-10, -j * 7, 2}, 1.4, edge);
    return;
  }
  const bool frame = s.gear >= 10 || id == 3 || heavy;
  float size = frame ? 8.5 : id == 1 ? 4.2 : 6.4;
  P bag = p + P{-9 - size * .38f, 0, -6};
  limb(bag - P{0, 0, 5}, bag + P{0, 0, 4}, size, cloth);
  plate(bag, size * 1.4, size * 2.25, 17, cloth);
  P rear = bag - P{size, 0, 0};
  plate(rear, 3, size * 1.8, 12, cloth);
  for (float j : {-1.f, 1.f}) {
    P seam = rear + P{-1, j * size * .72f, 0};
    limb(seam - P{0, 0, 7}, seam + P{1, 0, 8}, 1.15, dark);
    plate(seam + P{-1, 0, -1}, 1, 2.6, 2.8, edge);
    P pouch = bag + P{0, j * (size + 1), -1};
    limb(pouch - P{0, 0, 3}, pouch + P{0, 0, 3}, 3.1, cloth);
    plate(pouch, 7, 6, 1.5, dark);
  }
  for (int i = 0; i < 3; ++i)
    plate(rear + P{-1.6f, 0, .5f - i * 2.6f}, 1.2, size * 1.27, 1.35, edge);
  if (frame) {
    P roll = bag + P{-.5, 0, 9};
    limb(roll - P{0, 10, 0}, roll + P{0, 10, 0}, 4, heavy ? 0x3b4244 : 0x808269);
    for (float j : {-1.f, 1.f})
      limb(roll + P{0, j * 6, 0}, roll + P{0, j * 8, 0}, 4.35, dark);
  }
  if (id == 0 || id == 2 || heavy) {
    P radio = bag + P{0, size + 2, 6};
    plate(radio, 5, 4, 10, dark);
    P antenna = radio + P{-2 - s.sprint * 3, 1, 18 + sinf(s.time * 6) * .6f};
    limb(radio, antenna, .98, dark, .55);
    orb(antenna, 1.1, 0x222729);
    plate(radio + P{0, 0, 6}, 2, 3, 2, edge);
  }
  if (id == 0) {
    // The same three signal bars as the title, legible from behind.
    plate(rear + P{-2, 0, 4}, 2, 10, 5, dark);
    for (int i = -1; i <= 1; ++i)
      limb(rear + P{-3, i * 2.75f, 2.6}, rear + P{-3, i * 2.75f + 1, 5.4}, .95, amber);
  }
}

// Short depth samples add contact shadows under overlapping plates. Keep the
// edge light directional so it picks out the helmet, not a full-body outline.
void Rig::finishLight() {
  for (int y = 3; y < H - 3; ++y)
    for (int x = max(3, spans[y].lo); x < min(W - 3, spans[y].hi); ++x) {
      float z = depth[y][x];
      if (z < -250)
        continue;
      float d = z + 7;
      int cover = (depth[y-3][x] > d) + (depth[y][x-3] > d) + (depth[y][x+3] > d) +
                  (depth[y+3][x] > d);
      int light = 264 - 32 * cover;
      U c = pixels[y][x];
      bool lit = depth[y-2][x-1] < z - 16;
      bool side = depth[y-1][x+2] < z - 16;
      auto channel = [&](int shift, int key, int edge) {
        return min(255u, (((c >> shift) & 255) * light >> 8) + lit * key + side * edge);
      };
      pixels[y][x] = 0xff000000u | channel(16, 29, 37) << 16 | channel(8, 37, 24) << 8 |
                     channel(0, 41, 12);
    }
}
