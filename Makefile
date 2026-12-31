.PHONY: build engine test verify format

build: engine
	cargo fetch --locked
	./build.sh

engine:
	./fetch-model.sh dist/Engine

test:
	bash Tests/run.sh

verify: test build
	dist/PP.app/Contents/MacOS/PP --self-test

format:
	cargo fmt
	xcrun swift-format format -ir Mac Tests
