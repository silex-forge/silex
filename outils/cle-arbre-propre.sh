#!/usr/bin/env bash
# Fabrique la clé comme un utilisateur ou la publication la fabriquent :
# dans un arbre git neuf, détaché sur HEAD (target/cle-propre/silex, refait
# à chaque fois, sans cache de construction ni scénario joué), avec
# `outils/freres.sh` puis `cargo xtask cle`, `SILEX_WIFI_RESEAU` retiré de
# l'environnement. Vérifie les sommes, l'absence de réseau enregistré
# (`ssid=`) et, s'il est donné par `SILEX_SECRET_WIFI`, du mot de passe
# Wi-Fi d'essai.
#
# Usage : outils/cle-arbre-propre.sh
#
# C'est le cas que la CI ne joue pas en entier : elle reprend `target` d'un
# cache et joue les scénarios avant la clé. Ajouté après la 0.45.0, dont la
# clé ne se fabriquait pas hors d'un arbre où les scénarios avaient tourné.
# Les dépôts des briques sont attendus à côté de celui-ci (../ardoise…),
# comme pour outils/freres.sh ; rien n'y est écrit.
set -euo pipefail
unset SILEX_WIFI_RESEAU

root=$(cd "$(dirname "$0")/.." && pwd)
work="$root/target/cle-propre"
tree="$work/silex"
out="$tree/target/cle-pub"
briques=(ardoise basalte galet jaspe onyx opale quartz tourmaline)

if [[ -d $tree ]]; then
  git -C "$root" worktree remove --force "$tree"
fi
rm -rf "$tree"
mkdir -p "$work"
git -C "$root" worktree add -q --detach "$tree" HEAD
for name in "${briques[@]}"; do
  [[ -d $root/../$name/.git ]] || { echo "$name : dépôt absent ($root/../$name)" >&2; exit 1; }
  ln -sfn "$(cd "$root/../$name" && pwd)" "$work/$name"
done

cd "$tree"
outils/freres.sh
nice cargo xtask cle --out "$out" </dev/null
(cd "$out" && sha256sum -c --quiet SHA256SUMS)
if grep -rqaF -e 'ssid=' "$out"; then
  echo "réseau Wi-Fi enregistré sur la clé" >&2
  exit 1
fi
if [[ -n ${SILEX_SECRET_WIFI:-} ]] && grep -rqaF -e "$SILEX_SECRET_WIFI" "$out"; then
  echo "mot de passe Wi-Fi d'essai sur la clé" >&2
  exit 1
fi
echo "clé d'un arbre propre : $out"
