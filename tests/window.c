#include "winit-native/winit-native.h"
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    winit_Window* window;
} State;

void on_resumed(const winit_ActiveEventLoop* event_loop, void* user_data) {
    State* state = (State*) user_data;

    winit_WindowAttributes wa = {
        .title = "winit-native window",
        .width = 640,
        .height = 480,
        .resizable = true
    };
    state->window = winit_Window_new(event_loop, wa);
}

void on_window_event(const winit_ActiveEventLoop* event_loop, winit_WindowEvent window_event, void* user_data) {
    if (window_event.type == WINIT_WINDOW_EVENT_CLOSE_REQUESTED) {
        printf("Window close requested for ID: %lu\n", window_event.window_id);
        winit_EventLoop_exit(event_loop);
    }
}

int main() {
    State state = {0};
    winit_WindowCallbacks wc = {
        .user_data = &state,
        .resumed = on_resumed,
        .window_event = on_window_event
    };

    winit_EventLoop* el = winit_EventLoop_new();
    printf("Event-loop pointer: %p\n", el);

    winit_EventLoop_run(el, wc);

    winit_Window_drop(state.window);
    winit_EventLoop_drop(el);

    return EXIT_SUCCESS;
}
