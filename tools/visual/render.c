// Replay the actual PTY stream with libvterm, then render the final cells as SVG.
#include <vterm.h>
#include <stdio.h>
#include <stdlib.h>

static int rgb(VTermScreen *screen, VTermColor color) {
    vterm_screen_convert_color_to_rgb(screen, &color);
    return color.rgb.red * 65536 + color.rgb.green * 256 + color.rgb.blue;
}

int main(int argc, char **argv) {
    if (argc != 3) return 1;
    int w = atoi(argv[1]), h = atoi(argv[2]);
    if (w <= 0 || h <= 0 || w > 500 || h > 200) return 1;
    VTerm *term = vterm_new(h, w);
    vterm_set_utf8(term, 1);
    VTermScreen *screen = vterm_obtain_screen(term);
    vterm_screen_enable_altscreen(screen, 1);
    vterm_screen_reset(screen, 1);
    VTermColor fg, bg;
    vterm_color_rgb(&fg, 234, 234, 234);
    vterm_color_rgb(&bg, 18, 18, 18);
    vterm_screen_set_default_colors(screen, &fg, &bg);
    char block[8192];
    size_t n;
    while ((n = fread(block, 1, sizeof block, stdin))) vterm_input_write(term, block, n);
    vterm_screen_flush_damage(screen);
    VTermPos cursor;
    vterm_state_get_cursorpos(vterm_obtain_state(term), &cursor);
    printf("<svg xmlns='http://www.w3.org/2000/svg' width='%d' height='%d' font-family='JetBrainsMono Nerd Font,monospace' font-size='15'>", w*9, h*20);
    for (int pass=0; pass<2; pass++) {
        for (int y=0; y<h; y++) for (int x=0; x<w; x++) {
            VTermScreenCell c;
            vterm_screen_get_cell(screen, (VTermPos){y,x}, &c);
            int color = rgb(screen, (pass ^ c.attrs.reverse) ? c.fg : c.bg);
            if (!pass) {
                printf("<rect x='%d' y='%d' width='9' height='20' fill='#%06x'/>",x*9,y*20,color);
            } else if (c.chars[0] && c.chars[0]!=UINT32_MAX) {
                printf("<text x='%d' y='%d' fill='#%06x'%s%s%s>",x*9,y*20+15,color,
                    c.attrs.bold ? " font-weight='bold'" : "",
                    c.attrs.italic ? " font-style='italic'" : "",
                    c.attrs.underline ? " text-decoration='underline'" : "");
                for (int i=0; i<VTERM_MAX_CHARS_PER_CELL && c.chars[i]; i++) printf("&#%u;",c.chars[i]);
                printf("</text>");
            }
        }
    }
    printf("<rect x='%d' y='%d' width='2' height='20' fill='white'/></svg>",cursor.col*9,cursor.row*20);
    vterm_free(term);
}
