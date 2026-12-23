# KalibreOS's services: one program each, so any can be replaced alone.
{ rustPlatform, lib, bubblewrap, sqlite }:
rustPlatform.buildRustPackage {
  pname = "kalibre-services";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ./..;
    fileset = lib.fileset.unions [ ../services ../apps ];
  };
  sourceRoot = "source/services";
  cargoLock.lockFile = ../services/Cargo.lock;
  buildInputs = [ sqlite ];
  nativeCheckInputs = [ bubblewrap ];
  # What comes with KalibreOS.
  postInstall = "install -Dm644 -t $out/share/kalibre/apps ../apps/*.toml";
  # Nix builds inside walls of its own, where bubblewrap can't build more:
  # these run in tools/test.sh and on CI instead.
  checkFlags = [
    "--skip=sandbox::tests::an_app_sees_nothing_it_wasnt_given"
    "--skip=sandbox::tests::what_was_allowed_is_there_and_no_more"
    "--skip=sandbox::tests::an_app_that_plays_plug_ins_can_read_them"
    "--skip=tests::finds_connects_and_corrects"
  ];
  meta.license = lib.licenses.gpl3Only;
}
