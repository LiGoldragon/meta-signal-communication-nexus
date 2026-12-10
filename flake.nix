{
  description = "The Communication Nexus's configuration vocabulary, set one value at a time.";
  inputs.base.url = "github:LiGoldragon/build-base";
  inputs.ethos.url = "git+https://github.com/LiGoldragon/ethos-zero?ref=refs/heads/main&rev=ba3825763f6987f414cc17f6550d506f095aaa63";
  outputs = { self, base, ethos }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "meta-signal-communication-nexus-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check ${./src}/lib.rs ${./tests}/datom_contract.rs
        touch "$out"
      '';
      generated = pkgs.runCommand "meta-signal-communication-nexus-generated" {
        nativeBuildInputs = [ ethos.packages.${pkgs.stdenv.hostPlatform.system}.ethos-zero ];
      } ''
        ethos-zero "Generate.{ [ ${./ethos}/signal.ethos ] $PWD/generated }"
        diff -u ${./src/generated/signal.rs} generated/signal.rs
        touch "$out"
      '';
    };
    memberChecks = { check, ... }: {
      meta-signal-communication-nexus = check "meta-signal-communication-nexus" [ "default" "datom" ];
    };
  };
}
