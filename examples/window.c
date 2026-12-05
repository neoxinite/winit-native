#include "winit-native/winit-native.h"
#include <stdio.h>
#include <stdlib.h>

int main() {
    winit_WindowAttributes wa = {
        .title = "winit-native window",
        .width = 640,
        .height = 480,
        .resizable = true
    };

    winit_EventLoop* el = winit_EventLoop_new();
    printf("Event-loop pointer: %p\n", el);

    winit_Window* win = winit_Window_new(el, wa);
    printf("Window pointer: %p\n", win);

    winit_Window_drop(win);
    winit_EventLoop_drop(el);

    return EXIT_SUCCESS;
}
