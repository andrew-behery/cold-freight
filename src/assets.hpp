// Bundled assets use the same coordinate system on both renderer backends.
#include <cairo-ft.h>
#include <webp/decode.h>
#include <array>
#include <future>
extern "C" const unsigned char *bundle(size_t, size_t *);
static FT_Library ft;
static FT_Face faces[3];
static cairo_font_face_t *fonts[3];
static cairo_surface_t *sheets[5];
// Let the two largest material sheets decode while SDL opens the menu.
static future<cairo_surface_t *> loading[5];
static cairo_surface_t *decode(int);
static void prefetch() {
  for (int i : {2, 4})
    loading[i] = async(launch::async | launch::deferred, decode, i);
}
static float textScale = 1;
static bool openFonts() {
  if (FT_Init_FreeType(&ft))
    return false;
  for (int i = 0; i < 3; i++) {
    size_t n;
    const auto *data = bundle(i, &n);
    if (FT_New_Memory_Face(ft, data, n, 0, faces + i))
      return false;
    fonts[i] = cairo_ft_font_face_create_for_ft_face(faces[i], FT_LOAD_TARGET_LIGHT);
  }
  return true;
}
static void releaseSheet(int i) {
  if (loading[i].valid())
    sheets[i] = loading[i].get();
  if (sheets[i]) {
    cairo_surface_destroy(sheets[i]);
    sheets[i] = nullptr;
  }
}
static void closeArt() {
  for (int i = 0; i < 5; i++)
    releaseSheet(i);
  for (int i = 0; i < 3; i++) {
    cairo_font_face_destroy(fonts[i]);
    FT_Done_Face(faces[i]);
  }
  FT_Done_FreeType(ft);
}
static void fontface(double size, int font = 0) {
  cairo_set_font_face(ctx, fonts[font]);
  cairo_set_font_size(ctx, size);
  auto *opt = cairo_font_options_create();
  cairo_font_options_set_antialias(opt, CAIRO_ANTIALIAS_GRAY);
  cairo_font_options_set_hint_style(opt, CAIRO_HINT_STYLE_SLIGHT);
  cairo_set_font_options(ctx, opt);
  cairo_font_options_destroy(opt);
}
static cairo_surface_t *sheet(int i) {
  if (!sheets[i])
    sheets[i] = loading[i].valid() ? loading[i].get() : decode(i);
  return sheets[i];
}
static cairo_surface_t *decode(int i) {
  int w, h;
  size_t n;
  auto *data = bundle(i + 3, &n);
  if (!WebPGetInfo(data, n, &w, &h))
    abort();
  auto *img = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, w, h);
  int pitch = cairo_image_surface_get_stride(img);
  auto *bytes = cairo_image_surface_get_data(img);
  if (!WebPDecodeBGRAInto(data, n, bytes, h * pitch, pitch))
    abort();
  // The equipment sheet has an isolated studio black matte. Only remove the matte.
  if (i == 1 || i == 4) {
    for (int k = 0; k < h * pitch; k += 4) {
      int peak = max({bytes[k], bytes[k + 1], bytes[k + 2]});
      bytes[k + 3] = peak < 9 ? 0 : min(255, peak * (i == 4 ? 7 : 12));
      if (peak < 9)
        bytes[k] = bytes[k + 1] = bytes[k + 2] = 0;
    }
  }
  cairo_surface_mark_dirty(img);
  return img;
}
static void crop(cairo_surface_t *src, double sx, double sy, double sw, double sh, double x, double y,
                 double w, double h, double alpha = 1) {
  cairo_save(ctx);
  cairo_rectangle(ctx, x, y, w, h);
  cairo_clip(ctx);
  cairo_translate(ctx, x, y);
  cairo_scale(ctx, w / sw, h / sh);
  cairo_set_source_surface(ctx, src, -sx, -sy);
  cairo_pattern_set_filter(cairo_get_source(ctx), CAIRO_FILTER_BILINEAR);
  cairo_paint_with_alpha(ctx, alpha);
  cairo_restore(ctx);
}
static void patch(int tile, double x, double y, double w, double h, double opacity) {
  const int u = (tile % 3) * 418 + 5, v = (tile / 3) * 418 + 5;
  crop(sheet(2), u, v, 406, 406, x, y, w, h, opacity);
}
static Texture districtCard(int id) {
  begin(720, 405);
  if (id == 0) {
    crop(sheet(0), 232, 155, 707, 398, 0, 0, 720, 405);
    releaseSheet(0);
  } else {
    int j = id - 1;
    crop(sheet(3), 4 + (j % 3) * 482.6, 4 + (j / 3) * 271.5, 474, 263, 0, 0, 720, 405);
  }
  gradient(0, 144, 0, 406, ink, ink, 0, .98);
  return finish();
}
static Texture poster() {
  begin(1672, 941);
  crop(sheet(0), 0, 0, 1672, 941, 0, 0, 1672, 941);
  releaseSheet(0);
  gradient(0, 0, 650, 0, 0x080e11, 0x0c1318, .66, 0);
  gradient(0, 624, 0, 942, 0x080d10, 0x080d10, 0, .93);
  auto t = finish();
  t.w = 1440;
  t.h = 810;
  return t;
}
// Stencil plate. Cut registration notches into the letterforms, then expose metal at scuffs.
static Texture lettering() {
  begin(976, 450);
  for (int j = 0; j < 2; j++) {
    const char *word = j ? "FREIGHT" : "COLD";
    cairo_save(ctx);
    fontface(282, 1);
    cairo_text_extents_t ext;
    cairo_text_extents(ctx, word, &ext);
    cairo_translate(ctx, 3, j ? 239 : 3);
    cairo_scale(ctx, (j ? 954. : 620.) / ext.width, (j ? 201. : 216.) / ext.height);
    cairo_move_to(ctx, -ext.x_bearing, -ext.y_bearing);
    cairo_text_path(ctx, word);
    color(j ? 0xf1b45c : 0xf0eee1);
    cairo_fill(ctx);
    cairo_restore(ctx);
  }
  // Rail emblem continuing the top line.
  for (int i = 0; i < 3; i++) {
    double x = 654 + i * 87;
    path({x, 218, x + 85, 4, x + 144, 4, x + 59, 218}, i == 0 ? 0xe6e4d9 : 0xdea250);
  }
  cairo_set_operator(ctx, CAIRO_OPERATOR_DEST_OUT);
  for (int y : {142, 360})
    rect(0, y, 976, 4, ink, .92);
  for (int i = 0; i < 6200; i++) {
    double x = r(976), y = r(450);
    rect(x, y, r(16) ? 1 + r(3) : 4 + r(12), 1 + r(3), ink, .12 + .01 * r(66));
  }
  for (int j = 0; j < 80; j++) {
    int x = r(980), y = r(450);
    ln(x, y, x + 6 + r(39), y - r(11), ink, 1 + r(2), .43);
  }
  auto t = finish();
  t.w *= .81;
  return t;
}
static Texture gearIcon(int id) {
  begin(144, 144);
  int i = id - 32;
  crop(sheet(1), i % 4 * 280.5 + 4, i / 4 * 280.4 + 4, 272, 270, 0, 0, 144, 144);
  return finish(72, 72);
}

static Texture symbol(int id) {
  begin(64, 64);
  cairo_scale(ctx, 2, 2);
  const U c = 0xd4d9d4;
  switch (id) {
  case 0:
    for (int i = 0; i < 2; i++)
      path({5. + i * 10, 6, 15. + i * 10, 16, 5. + i * 10, 26}, ink, 3);
    break;
  case 1:
    ell(16, 13, 9, 9, c);
    ell(16, 13, 6.8, 6.8, ink);
    ell(16, 13, 3, 3, c);
    path({9, 19, 16, 28, 23, 19}, c, 2);
    break;
  case 2:
    path({9, 9, 11, 5, 21, 5, 23, 9, 26, 12, 26, 27, 6, 27, 6, 12, 9, 9}, c, 2);
    rect(11, 17, 10, 2, c);
    rect(11, 21, 10, 2, c);
    break;
  case 3:
    path({7, 5, 7, 12, 13, 16, 24, 27, 28, 23, 17, 12, 14, 5, 11, 4, 13, 10, 10, 12, 7, 5}, c, 1.8);
    break;
  case 4:
    for (int i = 0; i < 3; i++)
      path({4., 12. + i * 5., 16., 5. + i * 5., 28., 12. + i * 5., 16., 19. + i * 5., 4., 12. + i * 5.}, c,
           1.8);
    break;
  case 5:
    for (int i = 0; i < 3; i++)
      rect(5 + 8 * i, 19 - i * 6, 5, 8 + i * 6, c);
    break;
  case 6:
    path({16, 9, 5, 6, 5, 24, 16, 27, 27, 24, 27, 6, 16, 9, 16, 27}, c, 2);
    break;
  case 7:
    rect(5, 13, 22, 15, c);
    ell(16, 12, 8, 9, c);
    ell(16, 12, 5, 6, ink);
    ell(16, 19, 2.5, 2.5, ink);
    rect(15, 20, 2, 4, ink);
    break;
  case 8:
    path({16, 4, 29, 27, 3, 27, 16, 4}, amber, 2);
    rect(15, 12, 2, 7, amber);
    rect(15, 21, 2, 2, amber);
    break;
  case 9:
    path({5, 6, 16, 3, 27, 6, 26, 19, 16, 28, 6, 19, 5, 6}, c, 2);
    ln(10, 12, 22, 12, c, 2);
    ln(16, 7, 16, 20, c, 2);
    break;
  }
  return finish(32, 32);
}
