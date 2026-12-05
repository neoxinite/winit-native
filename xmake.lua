target("winit-native")
    set_kind("static")

    set_languages("c11")
    add_cflags("-Wall", "-Wextra")

    add_headerfiles("include/(winit-native/*.h)")
