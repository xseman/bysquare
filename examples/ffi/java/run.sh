#!/usr/bin/env bash

set -e

cd "$(dirname "${0}")" || exit 1

# Check if library exists in go/bin/ (platform-specific name)
case "$(uname -s)" in
    Darwin) LIB_NAME="libbysquare.dylib" ;;
    MINGW*|CYGWIN*|MSYS*) LIB_NAME="libbysquare.dll" ;;
    *) LIB_NAME="libbysquare.so" ;;
esac

if [ ! -f "../../../go/bin/${LIB_NAME}" ]; then
    echo "Error: ${LIB_NAME} not found in go/bin."
    echo "Run ../../build.sh first."
    exit 1
fi

if ! command -v javac &> /dev/null; then
    echo "Error: javac not found. Please install JDK 22+."
    exit 1
fi

echo "Compiling Java example..."
javac Example.java

echo "Running Java FFI example..."
export LD_LIBRARY_PATH=../../../go/bin:$LD_LIBRARY_PATH
export DYLD_LIBRARY_PATH=../../../go/bin:$DYLD_LIBRARY_PATH
java --enable-native-access=ALL-UNNAMED -Djava.library.path=../../../go/bin Example
