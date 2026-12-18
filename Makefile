.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1571 demo
serve: build
	./bin/ara1571 serve
grafico: build
	./bin/ara1571 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1571 grafico /tmp/ara1571-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1571-grafico-check.svg
	./bin/ara1571 demo > /dev/null
	./bin/ara1571 build exemplo/incidents.json > /dev/null
clean:
	cargo clean
