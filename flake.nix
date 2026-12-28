{
  description = "OOP Labs - GoodsReceipt Parser";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, rust-overlay, ... }:
  let
    system = "x86_64-linux";
    overlays = [ (import rust-overlay) ];
    pkgs = import nixpkgs { inherit system overlays; };

    rustToolchain = pkgs.rust-bin.nightly.latest.default.override {
      extensions = [
        "rust-src"
        "rust-analyzer"
        "clippy"
        "rustfmt"
        "miri"
      ];
    };

    devScripts = with pkgs; [
      (writeShellScriptBin "lint" ''cargo clippy --all-targets -- -D warnings'')
      (writeShellScriptBin "miri" ''cargo miri test'')
      (writeShellScriptBin "leak" ''cargo build --release && valgrind --tool=memcheck --leak-check=full ./target/release/oppo-lab-av'')
      (writeShellScriptBin "prof" ''cargo flamegraph --root'')
      (writeShellScriptBin "docs" ''cargo doc --no-deps --document-private-items --open'')
      (writeShellScriptBin "listing" ''find src -name '*.rs' -exec head -n 1000 {} + > listing.txt && echo "Листинг сохранён в listing.txt"'')
      (writeShellScriptBin "glg" ''git log --graph --all --oneline --decorate'')
    ];
  in
  {
    devShells.${system}.default = pkgs.mkShell {
      buildInputs = with pkgs; [
        rustToolchain
        valgrind
        cargo-flamegraph
      ] ++ devScripts;

      env.RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";

    };
  };
}