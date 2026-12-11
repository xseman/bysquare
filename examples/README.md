# Examples

Usage examples for the bysquare library across different platforms and languages.

## Browser

Web-based examples using HTML and JavaScript:

- [Browser Examples](browser/) - Vanilla JS, Lit, Preact, and PDF extraction

## CLI

Command-line examples:

- [CLI Examples](cli/) - Node.js, Go, and Rust CLI usage examples

## Node.js

Server-side examples:

- [Server](nodejs/server/) - Node.js/Bun/Deno integration

## FFI (Foreign Function Interface)

Use bysquare from other programming languages via C FFI:

- [Java](ffi/java/) - Using the Foreign Function & Memory API (JDK 19+)
- [C#](ffi/csharp/) - Using P/Invoke
- [PHP](ffi/php/) - Using FFI extension
- [Python](ffi/python/) - Using ctypes
- [Swift](ffi/swift/) - Using C interoperability
- [Dart](ffi/dart/) - Using dart:ffi

See [FFI README](ffi/README.md) for setup instructions.

## Quick Start

**Browser:** Serve the directory over HTTP, e.g. `cd browser && python3 -m http.server 8000`

**Node.js:**

```bash
cd nodejs/server && npm install && npm start
```

**CLI:**

```bash
npx bysquare pay encode cli/example.json
```

**FFI:** Build the library first:

```bash
cd ffi && ./build.sh
```

Then run language-specific examples (see individual directories).

## Related Documentation

- [TypeScript Library](../typescript/README.md)
- [Go Library](../go/README.md)
- [Rust Library](../rust/README.md)
