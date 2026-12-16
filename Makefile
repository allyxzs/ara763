# ARA 763 — Plantão Inteligente
.PHONY: build test demo montar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara763 demo

montar: build
	./bin/ara763 montar exemplo/escala.json

serve: build
	./bin/ara763 serve

grafico: build
	./bin/ara763 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara763 grafico /tmp/ara763-grafico-check.svg
	diff assets/grafico.svg /tmp/ara763-grafico-check.svg
	./bin/ara763 demo > /dev/null
	./bin/ara763 montar exemplo/escala.json > /dev/null

clean:
	cargo clean
