.PHONY:
cli-build:
	cd cli && cargo b

.PHONY:
ui-build:
	cargo build -p egui-ui

# Do it first:
# 	cargo install cargo-bundle
.PHONY:
ui-bundle:
	cd egui-ui && cargo bundle --release

.PHONY:
test:
	cargo t -p calc-core

assets/desktop/win/icon.ico: assets/desktop/icons/256x256@2x.png
	magick convert $< -define icon:auto-resize=256,128,48,32,16 $@

# Do it first:
#   rustup target add x86_64-pc-windows-gnu
.PHONY:
ui-windows-release: assets/desktop/win/icon.ico
	cd egui-ui && cargo build --target x86_64-pc-windows-gnu --release

.PHONY:
wasm-ui-release:
	cd egui-ui && trunk build --release --minify
