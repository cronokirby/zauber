# Development

## Checks

For CI or other such builds, use:

```
nix flake check  
```

which will run `cargo check`, `clippy`, and the tests.

For development, there's also:

```
just check  
```

available in the dev shell.
