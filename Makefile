.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1071 demo
serve: build
	./bin/ara1071 serve
grafico: build
	./bin/ara1071 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1071 grafico /tmp/ara1071-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1071-grafico-check.svg
	./bin/ara1071 demo > /dev/null
	./bin/ara1071 compare exemplo/rotas.json > /dev/null
clean:
	cargo clean
