with import <nixpkgs> {};

# nodejs

mkShell {
  packages = [
    nodejs_24
  ];
}
