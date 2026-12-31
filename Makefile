.PHONY: build engine test smoke verify format

build: engine
	cargo fetch --locked
	./build.sh

engine:
	./fetch-model.sh dist/Engine

test:
	bash tests/run.sh

smoke: test build
	for strings in resources/*.lproj; do lang=$${strings##*/}; lang=$${lang%.lproj}; dist/PP.app/Contents/MacOS/PP --test-menu -interfaceLanguage "$$lang" || exit 1; done
	dist/PP.app/Contents/MacOS/PP --self-test

verify: smoke
	dist/PP.app/Contents/MacOS/PP --test-document tests/integration/passage.txt

format:
	cargo fmt
	xcrun swift-format format -ir macos tests
