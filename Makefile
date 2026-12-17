.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1203 demo
grafico: build
	./bin/ara1203 grafico assets/grafico.svg
serve: build
	./bin/ara1203 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1203 grafico /tmp/ara1203-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1203-grafico-check.svg
	./bin/ara1203 demo > /dev/null
	./bin/ara1203 plan exemplo/tarefas.json > /dev/null
clean:
	cargo clean
