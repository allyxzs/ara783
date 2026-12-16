# ARA 783 — Cache de Consultas
.PHONY: build test demo simular serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara783 demo

simular: build
	./bin/ara783 simular exemplo/carga.json

serve: build
	./bin/ara783 serve

grafico: build
	./bin/ara783 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara783 grafico /tmp/grafico-783.svg
	diff assets/grafico.svg /tmp/grafico-783.svg
	./bin/ara783 demo > /dev/null
	./bin/ara783 simular exemplo/carga.json --json > /dev/null

clean:
	cargo clean
