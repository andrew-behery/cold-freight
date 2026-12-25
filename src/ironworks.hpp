// Authored UV bounds, excluding nearby cells and stray transparent fringes.
static void foundry(int prop, double x, double floor, double w, double h) {
  static constexpr int cells[][4] = {
    {43,9,240,300},     {382,3,174,306},    {691,0,188,304},    {950,0,292,310},
    {16,318,284,303},   {317,320,308,302},  {692,313,185,305},  {942,321,305,299},
    {43,625,239,308},   {308,627,319,308},  {635,626,296,312},  {944,626,301,300},
    {4,948,309,297},    {317,949,305,296},  {639,944,298,303},  {980,938,235,315}
  };
  auto &p = cells[prop];
  crop(sheet(5), p[0], p[1], p[2], p[3], x - w / 2, floor - h, w, h);
}
static void patina(int mat, double w, double h, double amount) {
  crop(sheet(6), 5 + (mat % 2) * 627, 5 + (mat / 2) * 627, 617, 617, 0, 0, w, h, amount);
}
static void yardFloor(int z, int kind, int n) {
  if (!kind || kind == 1) {
    rect(0, 0, 484, 484, 0x050b10, .22);
    return;
  }
  bool frozen = z == 0 || z == 6 || z == 12;
  bool mire = z == 1 || z == 5 || z == 8;
  bool mill = z == 3 || z == 9 || z == 11;
  // Let tracks, boardwalks, painted floor codes and crossing marks show through.
  double mix = kind == 3 || (z == 5 && kind == 2) ? .28 : z == 7 || z == 11 ? .33 : .52;
  patina(mire || kind == 4 ? 2 : mill ? 1 : 0, 484, 484, mix);
  rect(0, 0, 484, 484, frozen ? 0x0a131c : mill ? 0x1b0c08 : 0x0d0d10, frozen ? .25 : .21);
  // Broad coal stains and spills. They stay attached to the map as the camera moves.
  for (int j = 0; j < 5; j++) {
    cairo_save(ctx);
    cairo_translate(ctx, r(484), r(484));
    cairo_rotate(ctx, n * .78 + j * .96);
    cairo_scale(ctx, 1, .54);
    glow(0, 0, 82 + r(143), j % 2 || mire ? 0x080606 : 0x541905, .33);
    for (int i = 0; i < 15; i++) {
      double x = r(133) - 63, y = r(114) - 50;
      ell(x, y, 1 + r(10), 1 + r(5), ink, .19);
    }
    cairo_restore(ctx);
  }
  if (z == 3 || z == 9) {
    for (int j = 0; j < 2; j++) {
      double x = j ? 419 : 49;
      rect(x, 0, 23, 484, ink, .85);
      rect(x, 0, 2, 484, 0xc89472, .38);
      for (int y = 0; y < 484; y += 8)
        rect(x + 3, y, 17, 3, y % 32 ? 0xaa4214 : 0xf79840, .75);
      glow(x, 232, 203, 0xd84006, .21);
    }
  }
  if (kind == 2 && z != 5)
    for (int j : {76, 405})
      for (int i = 5; i < 473; i += 36)
        rect(i, j, 20, 3, 0xeeb96c, .48);
}
// Foundry windows. The trusses, traceries and warm panes are projected with
// the wall, so the gap between two walls remains obvious even at night.
static void arch(double x, double y, bool lit) {
  cairo_save(ctx);
  cairo_translate(ctx, x, y);
  U metal = 0x100f0e;
  path({0,37,0,14,5,6,15,0,25,6,30,14,30,37}, metal);
  path({3,34,3,15,8,8,15,4,22,8,27,15,27,34}, lit ? 0xec802b : 0x405258);
  if (lit) {
    glow(15, 23, 35, 0xfd6811, .39);
    glow(17, 24, 13, 0xffd98c, .91);
  }
  for (int i : {9,15,21})
    ln(i, i == 15 ? 3 : 9, i, 35, metal, 2);
  for (int i : {15,26})
    rect(2, i, 27, 2, metal);
  path({1,34,10,16,15,11,20,16,29,34}, metal, 1.9);
  path({0,36,0,14,5,6,15,0,25,6,30,14}, 0xc9a384, 1.5, .58);
  rect(-3, 36, 36, 4, 0x151515);
  rect(-3, 36, 36, 1, 0x9a8879);
  cairo_restore(ctx);
}
// Lamps and fire barrels are rendered at the map's existing light positions.
static Texture ironLamp(int id) {
  begin(196, 260);
  cairo_scale(ctx, 2, 2);
  ell(49, 111, 32, 11, 0x0c0808, .56);
  if (id == 1)
    foundry(1, 61, 115, 58, 110);
  else if (id == 6)
    foundry(6, 49, 117, 34, 64);
  else
    foundry(0, 49, 117, 48, 60);
  auto t = finish(98, 222);
  t.ox *= .5; t.oy *= .5; t.w *= .5; t.h *= .5;
  return t;
}
static Texture nightEdges() {
  begin(720, 405);
  cairo_scale(ctx, 360, 206);
  auto *g = cairo_pattern_create_radial(1, 1, .2, 1, 1, 1.39);
  stop(g, 0, 0x04060a, .015);
  stop(g, .45, 0x05090d, .09);
  stop(g, .76, 0x05070a, .26);
  stop(g, 1, 0x030406, .63);
  cairo_set_source(ctx, g);
  cairo_paint(ctx);
  cairo_pattern_destroy(g);
  return finish();
}
