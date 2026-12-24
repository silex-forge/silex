#!/usr/bin/env bash
# Dit quelles versions de Grès entrent dans une image de Silex, par quelle
# brique, et si ce sont les dernières.
#
# Usage : outils/gres-utilise.sh <arbre de Silex> <dernière version de Grès>
#
# Grès n'est pas copié dans `freres/` : les services d'Ardoise et de Quartz le
# prennent par git, à la révision écrite dans leur manifeste et leur verrou.
# Les `Cargo.lock` des briques construites pour elles-mêmes font donc foi.
# L'épinglage de `dependances.toml` est celui de l'outil d'assemblage, jamais
# dans l'image. Une ligne par version ; code 1 si un verrou manque ou si
# aucun ne nomme Grès.
set -euo pipefail

tree=${1:?arbre de Silex}
latest=${2:?dernière version de Grès}

old=""
list=""
for at in ardoise/services basalte galet quartz/services; do
  name=${at%/services}
  lock="$tree/freres/$at/Cargo.lock"
  [[ -f $lock ]] || { echo "gres : $lock absent" >&2; exit 1; }
  versions=$(awk '
    /^\[\[package\]\]/ { gres = 0 }
    /^name = "gres-/ { gres = 1 }
    /^version = / && gres { split($0, part, "\""); print part[2] }
  ' "$lock" | sort -uV)
  for version in $versions; do
    list+="$version $name"$'\n'
    [[ $version == "$latest" ]] || old=1
  done
done
[[ -n $list ]] || { echo "gres : aucune brique ne prend Grès" >&2; exit 1; }

printf '%s' "$list" | sort -V | awk '
  $1 != last { if (last != "") print "  gres " last " (pris par " by ")"; last = $1; by = $2; next }
  { by = by ", " $2 }
  END { print "  gres " last " (pris par " by ")" }
'
if [[ -n $old ]]; then
  echo "    dernière version publiée : $latest. Chaque brique épingle sa révision de Grès"
  echo "    dans son manifeste et son verrou, et sa copie est comparée à git : seule une"
  echo "    nouvelle version de la brique change de Grès."
fi
