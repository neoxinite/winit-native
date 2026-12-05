add_rules("mode.debug", "mode.release")

after_build(function(target)
    if target:kind() == "binary" then
        os.cp(target:targetfile(), "$(projectdir)/" .. target:name() .. "." .. get_config("mode"))
    elseif target:kind() == "static" or target:kind() == "shared" then
        os.cp(target:targetfile(), "$(projectdir)/")
    end
end)


add_includedirs("include/")


target("winit-native")
    -- config
    set_kind("static")
    set_languages("c11")
    add_cflags("-Wall", "-Wextra")

    -- public
    add_headerfiles("include/(winit-native/*.h)")

    on_load(function(target)
        target:add("linkdirs", target:targetdir(), {public = true})
        target:add("links", target:name(), {public = true})
    end)

    on_build(function(target)
        local argv = {"build"}
        if is_mode("release") then
            table.insert(argv, "--release")
        end

        os.vrunv("cargo", argv)

        local profile = is_mode("debug") and "debug" or "release"
        libfile = path.join("target", profile, "libwinit_native.a")

        os.mkdir(path.directory(target:targetfile()))
        os.cp(libfile, target:targetfile())
    end)



target("window")
    add_files("examples/window.c")
    add_deps("winit-native")
