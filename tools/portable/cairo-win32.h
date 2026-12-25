// Only used for Cairo's FreeType-only Windows build.
#undef WINVER
#undef _WIN32_WINNT
#define WINVER 0x0a00
#define _WIN32_WINNT 0x0a00
#define cairo_win32_dwrite_finalize() ((void)0)
