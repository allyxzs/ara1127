.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1127 demo
serve: build
	./bin/ara1127 serve
grafico: build
	./bin/ara1127 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1127 grafico /tmp/ara1127-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1127-grafico-check.svg
	./bin/ara1127 demo > /dev/null
	./bin/ara1127 diary exemplo/sessoes.json > /dev/null
clean:
	cargo clean
