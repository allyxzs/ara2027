.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2027 demo
serve: build
	./bin/ara2027 serve
grafico: build
	./bin/ara2027 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2027 grafico /tmp/ara2027-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2027-grafico-check.svg
	./bin/ara2027 demo > /dev/null
	./bin/ara2027 plan exemplo/tasks.json > /dev/null
clean:
	cargo clean
