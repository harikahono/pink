appid := "io.github.harikahono.Pink"
home := env_var("HOME")
bin-dir := home / ".local/bin"
share-dir := home / ".local/share"
unit-dir := home / ".config/systemd/user"

default: build-release

build-debug:
    cargo build -p pink -p pink-applet

build-release:
    cargo build --release -p pink -p pink-applet

run:
    cargo run -p pink

install: build-release
    install -Dm0755 target/release/pink {{bin-dir}}/pink
    install -Dm0755 target/release/pink-applet {{bin-dir}}/pink-applet
    install -Dm0644 pink-applet/resources/pink.service {{unit-dir}}/pink.service
    install -Dm0644 pink-applet/resources/app.desktop {{share-dir}}/applications/{{appid}}.desktop
    install -Dm0644 pink-applet/resources/app.metainfo.xml {{share-dir}}/metainfo/{{appid}}.metainfo.xml
    install -Dm0644 assets/pink-256.png {{share-dir}}/icons/hicolor/256x256/apps/{{appid}}.png
    install -Dm0644 assets/pink-symbolic.svg {{share-dir}}/icons/hicolor/scalable/apps/{{appid}}-symbolic.svg
    systemctl --user daemon-reload
    systemctl --user enable --now pink

uninstall:
    -systemctl --user disable --now pink
    rm -f {{bin-dir}}/pink {{bin-dir}}/pink-applet {{unit-dir}}/pink.service {{share-dir}}/applications/{{appid}}.desktop {{share-dir}}/metainfo/{{appid}}.metainfo.xml {{share-dir}}/icons/hicolor/256x256/apps/{{appid}}.png {{share-dir}}/icons/hicolor/scalable/apps/{{appid}}-symbolic.svg
    -systemctl --user daemon-reload
