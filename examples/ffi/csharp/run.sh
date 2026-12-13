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

# Check if dotnet is available
if ! command -v dotnet &> /dev/null; then
    echo "Error: dotnet not found"
    echo "Install .NET SDK from https://dotnet.microsoft.com/download"
    exit 1
fi

echo "Running C# FFI example..."
echo "============================"
export LD_LIBRARY_PATH=../../../go/bin:$LD_LIBRARY_PATH
export DYLD_LIBRARY_PATH=../../../go/bin:$DYLD_LIBRARY_PATH
dotnet run
