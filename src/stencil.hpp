// Original carriage lettering. Draw the outlines at the final display resolution,
// on a 20-unit cap line. The counters are bridged only at larger sizes.
namespace stencil {
static int width(char c) {
  switch (c) {
  case ' ': return 5;
  case 'I': return 4;
  case '1': return 8;
  case 'L': case 'F': case 'E': case 'T': case 'J': return 11;
  case 'M': case 'W': return 16;
  case 'A': case 'N': case 'V': case 'X': case 'Y': case 'K': return 14;
  default: return 12;
  }
}
static int measure(const char *msg) {
  int advance = 0;
  bool letters = false;
  for (auto p = msg; *p; ++p) {
    if (*p >= 'A' && *p <= 'Z')
      letters = true;
    else if (*p != ' ' && *p != '/' && *p != '?' && (*p < '0' || *p > '9'))
      return 0;
    advance += width(*p) + 2;
  }
  return letters ? advance - 2 : 0;
}
static void glyph(char c, bool bridge) {
  auto outline = [](initializer_list<double> coords) {
    auto p = coords.begin();
    cairo_move_to(ctx, *p, p[1]);
    for (p += 2; p < coords.end(); p += 2)
      cairo_line_to(ctx, *p, p[1]);
    cairo_close_path(ctx);
  };
  auto block = [](double x, double y, double w, double h) { cairo_rectangle(ctx, x, y, w, h); };
  switch (c) {
  case 'A':
    outline({0,20, 4.4,0, 9.6,0, 14,20, 9.7,20, 9,16, 5,16, 4.3,20});
    outline({5.5,12.5, 7,4, 8.5,12.5}); break;
  case 'B':
    outline({0,0, 9,0, 12,3, 12,8, 10,10, 12,12, 12,17, 9,20, 0,20});
    block(4,3.5,4,4.7); block(4,11.7,4,4.8); break;
  case 'C':
    outline({3,0, 9,0, 12,3, 12,7.5, 8,7.5, 8,4, 4,4, 4,16, 8,16, 8,12.5,
             12,12.5, 12,17, 9,20, 3,20, 0,17, 0,3}); break;
  case 'D':
    outline({0,0, 8,0, 12,4, 12,16, 8,20, 0,20});
    outline({4,4, 7,4, 8,5, 8,15, 7,16, 4,16}); break;
  case 'E':
    outline({0,0, 11,0, 11,4, 4,4, 4,8, 10,8, 9,12, 4,12, 4,16, 11,16, 11,20, 0,20}); break;
  case 'F':
    outline({0,0, 11,0, 11,4, 4,4, 4,8.5, 10,8.5, 9,12.5, 4,12.5, 4,20, 0,20}); break;
  case 'G':
    outline({3,0, 9,0, 12,3, 12,6.5, 8,6.5, 8,4, 4,4, 4,16, 8.3,16, 8.3,12.5,
             6,12.5, 6,9, 12,9, 12,20, 3,20, 0,17, 0,3}); break;
  case 'H':
    outline({0,0, 4,0, 4,8, 8,8, 8,0, 12,0, 12,20, 8,20, 8,12, 4,12, 4,20, 0,20}); break;
  case 'I': block(0,0,4,20); break;
  case 'J':
    outline({7,0, 11,0, 11,17, 8,20, 3,20, 0,17, 0,12, 4,12, 4,16, 7,16}); break;
  case 'K':
    outline({0,0, 4,0, 4,8, 9,0, 13.7,0, 7.8,9.2, 14,20, 9,20, 5.2,12.8, 4,14.6, 4,20, 0,20}); break;
  case 'L': outline({0,0, 4,0, 4,16, 11,16, 10,20, 0,20}); break;
  case 'M':
    outline({0,20, 0,0, 4.6,0, 8,9.6, 11.4,0, 16,0, 16,20, 12,20, 12,9.1,
             9,16.8, 7,16.8, 4,9.1, 4,20}); break;
  case 'N':
    outline({0,20, 0,0, 4,0, 10,11.3, 10,0, 14,0, 14,20, 10,20, 4,8.7, 4,20}); break;
  case 'Q': case 'O': case '0':
    outline({3,0, 9,0, 12,3, 12,17, 9,20, 3,20, 0,17, 0,3});
    block(4,4,4,12); break;
  case 'P':
    outline({0,20, 0,0, 9,0, 12,3, 12,10, 9,13, 4,13, 4,20});
    block(4,3.7,4,5.6); break;
  case 'R':
    outline({0,20, 0,0, 9,0, 12,3, 12,9, 9.2,11.8, 12,20, 7.8,20, 5.3,12.5, 4,12.5, 4,20});
    block(4,3.7,4,5.1); break;
  case 'S':
    outline({3,0, 9,0, 12,3, 12,6.5, 8,6.5, 8,3.7, 4,3.7, 4,7.1, 12,10.4,
             12,17, 9,20, 3,20, 0,17, 0,13.5, 4,13.5, 4,16.3, 8,16.3, 8,13, 0,9.6, 0,3}); break;
  case 'T': outline({0,0, 11,0, 11,4, 7.5,4, 7.5,20, 3.5,20, 3.5,4, 0,4}); break;
  case 'U': outline({0,0, 4,0, 4,16, 8,16, 8,0, 12,0, 12,17, 9,20, 3,20, 0,17}); break;
  case 'V': outline({0,0, 4.5,0, 7,14, 9.5,0, 14,0, 9.7,20, 4.3,20}); break;
  case 'W':
    outline({0,0, 3.8,0, 4.7,13, 6.6,3, 9.4,3, 11.3,13, 12.2,0, 16,0,
             14,20, 9.8,20, 8,11.4, 6.2,20, 2,20}); break;
  case 'X':
    outline({0,0, 4.7,0, 7,6.2, 9.3,0, 14,0, 9.5,9.8, 14,20, 9.3,20, 7,13.4, 4.7,20, 0,20, 4.5,9.8}); break;
  case 'Y': outline({0,0, 4.6,0, 7,8, 9.4,0, 14,0, 9,12.5, 9,20, 5,20, 5,12.5}); break;
  case 'Z': outline({0,0, 12,0, 12,3.5, 5,16, 12,16, 12,20, 0,20, 0,16.5, 7,4, 0,4}); break;
  case '1': outline({0,3, 4,0, 8,0, 8,20, 4,20, 4,4.8, 0,7.2}); break;
  case '2':
    outline({0,3, 3,0, 9,0, 12,3, 12,9, 4,14.5, 4,16, 12,16, 12,20, 0,20,
             0,12.5, 8,7, 8,4, 4,4, 4,7, 0,7}); break;
  case '3':
    outline({0,3, 3,0, 9,0, 12,3, 12,8, 10,10, 12,12, 12,17, 9,20, 3,20, 0,17,
             0,14, 4,14, 4,16.3, 8,16.3, 8,11.8, 4,11.8, 4,8.2, 8,8.2, 8,3.7, 4,3.7, 4,6, 0,6}); break;
  case '4':
    outline({4,0, 8,0, 4,12, 7,12, 7,7, 10.8,7, 10.8,12, 12,12, 12,15.5, 10.8,15.5,
             10.8,20, 7,20, 7,15.5, 0,15.5, 0,12}); break;
  case '5':
    outline({0,0, 12,0, 12,4, 4,4, 4,7.6, 9,7.6, 12,10.6, 12,17, 9,20, 3,20, 0,17,
             0,14, 4,14, 4,16.3, 8,16.3, 8,11.3, 0,11.3}); break;
  case '6': case '9':
    if (c == '9') { cairo_translate(ctx, 12, 20); cairo_scale(ctx, -1, -1); }
    outline({0,3, 3,0, 9,0, 12,3, 12,5.5, 8,5.5, 8,3.6, 4,3.6, 4,8, 9,8, 12,11,
             12,17, 9,20, 3,20, 0,17}); block(4,11.5,4,4.9); break;
  case '7': outline({0,0, 12,0, 12,3.5, 6,20, 1.5,20, 7.6,4, 0,4}); break;
  case '8':
    outline({0,3, 3,0, 9,0, 12,3, 12,8, 10,10, 12,12, 12,17, 9,20, 3,20,
             0,17, 0,12, 2,10, 0,8}); block(4,3.6,4,4.6); block(4,11.8,4,4.6); break;
  case '?':
    outline({0,3, 3,0, 9,0, 12,3, 12,8, 8,12, 8,14, 4,14, 4,10.5, 8,6.5,
             8,4, 4,4, 4,7, 0,7}); block(4,16,4,4); break;
  case '/': outline({0,20, 8,0, 12,0, 4,20}); break;
  }
  cairo_fill(ctx);
  if (c == 'Q')
    path({5,13, 8.5,13, 12,20, 8.5,20}, 0xffffff);
  if (!bridge) return;
  cairo_set_operator(ctx, CAIRO_OPERATOR_DEST_OUT);
  if (c == 'O' || c == 'D' || c == 'Q')
    block(5.5,0,1,20);
  if (c == 'R' || c == 'B' || c == 'P')
    block(5.5,0,1,4);
  if (c == 'B') block(5.5,16,1,4);
  if (c == 'A') block(6.5,0,1,9);
  cairo_fill(ctx);
}
static void draw(const char *msg, double x, double y, double w, double h, U inkColor) {
  cairo_save(ctx);
  cairo_translate(ctx, x, y);
  cairo_scale(ctx, w / measure(msg), h / 20);
  cairo_set_fill_rule(ctx, CAIRO_FILL_RULE_EVEN_ODD);
  color(inkColor);
  for (auto p = msg; *p; ++p) {
    cairo_save(ctx);
    glyph(*p, h >= 21);
    cairo_restore(ctx);
    cairo_translate(ctx, width(*p) + 2, 0);
  }
  cairo_restore(ctx);
}
} // namespace stencil
