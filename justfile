# Cross-platform windows thing
[macos]
windows +ARGS:
    cargo xwin {{ ARGS }} -p kilo-alloc --target x86_64-pc-windows-msvc
