# ARA 803 — Música Generativa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara803 demo

serve: build
	./bin/ara803 serve

grafico: build
	./bin/ara803 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara803 grafico /tmp/grafico-803.svg
	diff assets/grafico.svg /tmp/grafico-803.svg

clean:
	cargo clean
