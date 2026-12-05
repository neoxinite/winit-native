#include <SDL3/SDL.h>
#include <stdio.h>
#include <stdlib.h>

#include "winit-native/winit-native.h"


typedef struct {
    winit_Window* window;
    SDL_Window* sdl_window;
    SDL_Renderer* renderer;
} State;


static void on_resumed(const winit_ActiveEventLoop* event_loop, void* user_data) {
    State* state = (State*)user_data;

    winit_WindowAttributes wa = winit_WindowAttributes_default();
    wa.title = "winit-native";
    wa.width = 640;
    wa.height = 480;

    state->window = winit_Window_new(event_loop, wa);
    if (!state->window) {
        const char* err = NULL;
        fprintf(stderr, "winit_Window_new failed\n");
        (void)err;
        winit_EventLoop_exit(event_loop);
        return;
    }

    winit_WindowHandle handle = {0};
    if (winit_Window_handle(state->window, &handle) != WINIT_OK) {
        fprintf(stderr, "winit_Window_handle failed\n");
        winit_EventLoop_exit(event_loop);
        return;
    }

    if (handle.type == WINIT_HANDLE_WAYLAND) {
        SDL_SetPointerProperty(
            SDL_GetGlobalProperties(),
            SDL_PROP_GLOBAL_VIDEO_WAYLAND_WL_DISPLAY_POINTER,
            handle.data.wayland.display
        );
    }

    if (!SDL_Init(SDL_INIT_VIDEO)) {
        fprintf(stderr, "SDL_Init failed: %s\n", SDL_GetError());
        winit_EventLoop_exit(event_loop);
        return;
    }

    SDL_PropertiesID props = SDL_CreateProperties();
    SDL_SetNumberProperty(props, SDL_PROP_WINDOW_CREATE_WIDTH_NUMBER, 640);
    SDL_SetNumberProperty(props, SDL_PROP_WINDOW_CREATE_HEIGHT_NUMBER, 480);
    switch (handle.type) {
        case WINIT_HANDLE_WAYLAND:
            SDL_SetBooleanProperty(
                props,
                SDL_PROP_WINDOW_CREATE_WAYLAND_SURFACE_ROLE_CUSTOM_BOOLEAN,
                true
            );
            SDL_SetPointerProperty(
                props,
                SDL_PROP_WINDOW_CREATE_WAYLAND_WL_SURFACE_POINTER,
                handle.data.wayland.surface
            );
            break;
        case WINIT_HANDLE_XLIB:
            SDL_SetNumberProperty(
                props,
                SDL_PROP_WINDOW_CREATE_X11_WINDOW_NUMBER,
                (Sint64)handle.data.xlib.window
            );
            break;
        default:
            fprintf(stderr, "Unsupported handle type: %d\n", handle.type);
            SDL_DestroyProperties(props);
            winit_EventLoop_exit(event_loop);
            return;
    }

    state->sdl_window = SDL_CreateWindowWithProperties(props);
    SDL_DestroyProperties(props);
    if (!state->sdl_window) {
        fprintf(stderr, "SDL_CreateWindowWithProperties failed: %s\n", SDL_GetError());
        winit_EventLoop_exit(event_loop);
        return;
    }

    state->renderer = SDL_CreateRenderer(state->sdl_window, NULL);
    if (!state->renderer) {
        fprintf(stderr, "SDL_CreateRenderer failed: %s\n", SDL_GetError());
        winit_EventLoop_exit(event_loop);
        return;
    }

    SDL_SetRenderDrawColor(state->renderer, 0, 0, 255, 255);
    SDL_RenderClear(state->renderer);
    SDL_FRect rect = {0.0f, 0.0f, 64.0f, 64.0f};
    SDL_SetRenderDrawColor(state->renderer, 255, 255, 255, 255);
    SDL_RenderFillRect(state->renderer, &rect);
    SDL_RenderPresent(state->renderer);
}


static void on_window_event(
    const winit_ActiveEventLoop* event_loop,
    winit_WindowEvent window_event,
    void* user_data
) {
    (void)user_data;
    if (window_event.type == WINIT_WINDOW_EVENT_CLOSE_REQUESTED) {
        winit_EventLoop_exit(event_loop);
    }
}



int main(void) {
    State state = {0};
    winit_WindowCallbacks wc = {
        .user_data = &state,
        .resumed = on_resumed,
        .window_event = on_window_event,
    };

    winit_EventLoop* el = winit_EventLoop_new();
    winit_EventLoop_run(el, wc);

    if (state.renderer) SDL_DestroyRenderer(state.renderer);
    if (state.sdl_window) SDL_DestroyWindow(state.sdl_window);
    SDL_Quit();

    winit_Window_drop(state.window);
    winit_EventLoop_drop(el);

    return EXIT_SUCCESS;
}
