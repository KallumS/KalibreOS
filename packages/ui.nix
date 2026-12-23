# KalibreOS's own windows: the bar, the Explorer and Settings.
{ stdenv, lib, cmake, ninja, qt6, kdePackages, makeFontsConf, inter }:
stdenv.mkDerivation {
  pname = "kalibre-ui";
  version = "0.1.0";
  src = ../ui;
  nativeBuildInputs = [ cmake ninja qt6.wrapQtAppsHook ];
  buildInputs = [ qt6.qtbase qt6.qtdeclarative qt6.qtmultimedia qt6.qtwayland qt6.qtsvg kdePackages.layer-shell-qt ];
  FONTCONFIG_FILE = makeFontsConf { fontDirectories = [ inter ]; };
  doCheck = true;
  meta.license = lib.licenses.gpl3Only;
}
