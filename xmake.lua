add_rules("mode.debug", "mode.release")
add_rules("plugin.compile_commands.autoupdate")


after_build(function(target)
    if target:kind() == "binary" then
        os.cp(target:targetfile(), "$(projectdir)/" .. target:name() .. "." .. get_config("mode"))

    elseif target:kind() == "static" or target:kind() == "shared" then
        os.cp(target:targetfile(), "$(projectdir)/")

    end
end)


add_includedirs("include/")


target("winit-native")
    ---@diagnostic disable-next-line
    set_basename("winit_native")
    set_kind("$(kind)")

    set_languages("c11")
    add_cflags("-Wall", "-Wextra")
    add_headerfiles("include/(winit-native/*.h)")


    on_load(function(target)
        target:add("links", target:basename(), {public = true})
        target:add("linkdirs", target:targetdir(), {public = true})
    end)


    on_build(function(target)
        local argv = {"build"}
        if is_mode("release") then
            table.insert(argv, "--release")
        end

        os.vrunv("cargo", argv)

        local mode = is_mode("debug") and "debug" or "release"
        libfile = path.join("target", mode, path.filename(target:targetfile()))

        ---@diagnostic disable-next-line
        os.mkdir(path.directory(target:targetfile()))
        ---@diagnostic disable-next-line
        os.cp(libfile, target:targetfile())
    end)

target_end()



add_requires("libsdl3", {system = true, optional = true})

-- basic window test
target("window") add_files("tests/window.c") add_deps("winit-native")
-- gluing with sdl
target("sdl") add_files("tests/sdl.c") add_deps("winit-native") add_packages("libsdl3")
