.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1487 demo
serve: build
	./bin/ara1487 serve
grafico: build
	./bin/ara1487 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1487 grafico /tmp/ara1487-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1487-grafico-check.svg
	./bin/ara1487 demo > /dev/null
	./bin/ara1487 timeline exemplo/milestones.json > /dev/null
clean:
	cargo clean
