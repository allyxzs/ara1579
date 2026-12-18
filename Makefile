.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1579 demo
grafico: build
	./bin/ara1579 grafico assets/grafico.svg
serve: build
	./bin/ara1579 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1579 grafico /tmp/ara1579-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1579-grafico-check.svg
	./bin/ara1579 demo > /dev/null
	./bin/ara1579 check exemplo/order.json > /dev/null
clean:
	cargo clean
