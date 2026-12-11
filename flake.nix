{
  description = "The Communication Nexus's configuration vocabulary, set one value at a time.";
  inputs.base.url = "git+https://github.com/LiGoldragon/build-base?ref=refs/heads/main&rev=a019d3d7daedec5f799fbd11ec85b432a36eb15a";
  inputs.ethos.url = "git+https://github.com/LiGoldragon/ethos-zero?ref=refs/heads/main&rev=f7c5925d594e424126fdd999a4c3e02fd92c9671";
  inputs.ethos.inputs.base.follows = "base";
  outputs = { self, base, ethos }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "meta-signal-communication-nexus-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check ${./src}/lib.rs ${./tests}/datom_contract.rs
        touch "$out"
      '';
      generated = pkgs.runCommand "meta-signal-communication-nexus-generated" {
        nativeBuildInputs = [ ethos.packages.${pkgs.stdenv.hostPlatform.system}.ethos-zero ];
        configuration = ./checks/configuration;
      } ''
        # The generator reads its limits from $XDG_CONFIG_HOME/nexus/ethos-zero.datom.
        export XDG_CONFIG_HOME="$configuration"
        ethos-zero "Generate.{ [ ${./ethos}/signal.ethos ] $PWD/generated }"
        diff -u ${./src/generated/signal.rs} generated/signal.rs
        touch "$out"
      '';
    };
    memberChecks = { check, ... }: {
      meta-signal-communication-nexus = check "meta-signal-communication-nexus" [ "default" "datom" "translating" ];
    };
  };
}
