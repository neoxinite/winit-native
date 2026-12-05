add_requires("cargo::winit 0.30.13")

target("winit-native")
    -- config
    set_kind("static")
    set_languages("c11")
    add_cflags("-Wall", "-Wextra")

    -- public
    add_headerfiles("include/(winit-native/*.h)")

    -- source
    add_files("src/*.rs")
    add_packages("cargo::winit")
