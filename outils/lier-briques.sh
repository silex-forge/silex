#!/usr/bin/env bash
# Pose dans <dossier> un lien vers le dépôt de chaque brique, là où
# outils/freres.sh les cherche : à côté de l'arbre détaché <dossier>/silex.
#
# Usage : outils/lier-briques.sh <dossier des dépôts> <dossier> <brique>…
#
# Tout est contrôlé avant de poser quoi que ce soit : chaque brique a son
# dépôt ; à la place de son lien, il n'y a rien, ou déjà un lien vers lui ;
# <dossier>/silex est absent, ou un arbre de travail de ce dépôt-ci. Tout le
# reste est refusé par son nom, et rien n'est jamais effacé ni remplacé ici.
#
# Pas de verrou : sans `-f`, `ln -sT` échoue sur ce qui serait apparu depuis
# le contrôle, au lieu de l'écraser ou de poser le lien dedans.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
depots=$(cd "${1:?dossier des dépôts}" && pwd)
dossier=$(cd "${2:?dossier où poser les liens}" && pwd)
shift 2

# Le dossier git commun d'un arbre, en absolu.
commun() { git -C "$1" rev-parse --path-format=absolute --git-common-dir; }

for name in "$@"; do
  # `.git` est un fichier dans un arbre de travail : les deux conviennent.
  [[ -e $depots/$name/.git ]] || { echo "$name : dépôt absent ($depots/$name)" >&2; exit 1; }
  lien="$dossier/$name"
  if [[ (-e $lien || -L $lien) && ! (-L $lien && $lien -ef $depots/$name) ]]; then
    echo "$name : $lien n'est pas un lien vers $depots/$name ; le déplacer ou l'effacer, puis relancer" >&2
    exit 1
  fi
done
silex="$dossier/silex"
if [[ -e $silex || -L $silex ]]; then
  # `.git` y est un fichier : ni un dossier quelconque, ni un autre dépôt.
  [[ ! -L $silex && -f $silex/.git && $(commun "$silex") == "$(commun "$root")" ]] || {
    echo "silex : $silex n'est pas un arbre de travail de $root ; le déplacer ou l'effacer, puis relancer" >&2
    exit 1
  }
fi

for name in "$@"; do
  [[ -L $dossier/$name ]] || ln -sT "$depots/$name" "$dossier/$name"
done
