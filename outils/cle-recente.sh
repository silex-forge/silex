#!/usr/bin/env bash
# Fabrique une clé de démarrage de Silex avec la version la plus récente de
# chaque brique (Ardoise, Basalte, Galet, Jaspe, Onyx, Opale, Quartz, Tourmaline),
# sans toucher à l'épinglage officiel de `dependances.toml`.
#
# Grès n'est pas une brique qu'on choisit ici : Ardoise et Quartz épinglent
# chacun leur révision. Le script dit lesquelles entrent dans la clé et
# quelle est la dernière (outils/gres-utilise.sh).
#
# Usage : outils/cle-recente.sh [--local] [--sans-essai] [--usb] [--micrologiciel-realtek]
#   (défaut)      dernière version PUBLIÉE de chaque brique (dernier tag de
#                 origin/main, après git fetch)
#   --local       tête de la branche main LOCALE de chaque brique (même non
#                 publiée ; l'arbre de travail n'est jamais lu)
#   --sans-essai  ne démarre pas la clé sous QEMU avant de la livrer
#   --usb         écrit la clé sur la clé USB d'étiquette SILEX si elle est
#                 branchée, vérifie les sommes, puis la démonte
#   --micrologiciel-realtek
#                 met sur la clé le micrologiciel Realtek (SILEX_WIFI_FW, sinon
#                 celui de linux-firmware) et sa licence (SILEX_WIFI_LICENCE,
#                 sinon LICENCE.rtlwifi_firmware.txt installé) ; sans cette
#                 option, la clé n'a aucun micrologiciel. --micrologiciel-intel
#                 est refusée : une clé ne porte jamais celui d'Intel.
#
# Le travail se fait dans un arbre git détaché sous target/cle-recente/ (la
# compilation y reste en cache d'une fois sur l'autre) ; la clé est posée dans
# target/cle-recente/cle/. Les dépôts des briques sont attendus à côté de
# celui-ci (../ardoise, ../basalte…), comme pour outils/freres.sh.
#
# Une combinaison de versions récentes n'a jamais été éprouvée ensemble :
# l'essai sous QEMU (scénario « bureau ») vérifie seulement qu'elle démarre
# jusqu'au bureau. Ce n'est pas la porte de l'assemblage.
set -euo pipefail
# Comme outils/cle-arbre-propre.sh : aucun réseau enregistré sur la clé.
unset SILEX_WIFI_RESEAU

mode=publie
essai=1
usb=0
micrologiciels=()
for arg in "$@"; do
  case $arg in
    --local) mode=local ;;
    --sans-essai) essai=0 ;;
    --usb) usb=1 ;;
    --micrologiciel-realtek) micrologiciels+=(--micrologiciel-realtek) ;;
    --micrologiciel-intel)
      echo "--micrologiciel-intel refusée : une clé ne porte jamais le micrologiciel Intel (cargo xtask build --micrologiciel-intel pour une ESP)" >&2
      exit 2
      ;;
    -h | --help)
      sed -n '2,/^set -euo/{/^#/p}' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "option inconnue : $arg (voir --help)" >&2
      exit 2
      ;;
  esac
done

root=$(cd "$(dirname "$0")/.." && pwd)
work="$root/target/cle-recente"
tree="$work/silex"
out="$work/cle"
briques=(ardoise basalte galet jaspe onyx opale quartz tourmaline)
mkdir -p "$work"
# outils/freres.sh cherche les briques à côté de l'arbre de Silex. Fait
# d'abord : un dépôt absent, autre chose que le lien d'une brique ou un
# `silex` étranger arrête tout ici.
"$root/outils/lier-briques.sh" "$root/.." "$work" "${briques[@]}"

# 1. Révision retenue pour chaque brique.
pins=""
resume=""
for name in "${briques[@]}"; do
  repo="$root/../$name"
  if [[ $mode == publie ]]; then
    git -C "$repo" fetch -q --tags origin
    tag=$(git -C "$repo" describe --tags --abbrev=0 origin/main 2>/dev/null) || {
      echo "$name : aucun tag publié sur origin/main" >&2
      exit 1
    }
    rev=$(git -C "$repo" rev-parse "$tag^{commit}")
    label=$tag
  else
    rev=$(git -C "$repo" rev-parse main)
    label="main $(git -C "$repo" log -1 --format=%h main)"
  fi
  version=$(git -C "$repo" show "$rev:Cargo.toml" | grep -m1 '^version' | cut -d'"' -f2 || true)
  pins+="$name $rev ${version:-?}"$'\n'
  resume+="  $name ${version:-?} ($label)"$'\n'
done
# La dernière version publiée de Grès (en --local, celle que le dépôt connaît
# déjà), pour dire si la clé la porte.
gres="$root/../gres"
[[ -e $gres/.git ]] || { echo "gres : dépôt absent ($gres)" >&2; exit 1; }
if [[ $mode == publie ]]; then
  git -C "$gres" fetch -q --tags origin
fi
gres_rev=$(git -C "$gres" describe --tags --abbrev=0 origin/main) || {
  echo "gres : aucun tag publié sur origin/main" >&2
  exit 1
}
gres_latest=$(git -C "$gres" show "$gres_rev:Cargo.toml" | grep -m1 '^version' | cut -d'"' -f2)
echo "Briques retenues ($mode) :"
printf '%s' "$resume"

# 2. Arbre de Silex détaché, à jour de la branche courante, avec ces révisions.
silex_rev=$(git -C "$root" rev-parse HEAD)
if [[ -d $tree ]]; then
  git -C "$tree" checkout -q -- dependances.toml Cargo.lock
  git -C "$tree" checkout -q --detach "$silex_rev"
else
  git -C "$root" worktree add -q --detach "$tree" "$silex_rev"
fi
# Dans chaque table d'une brique, `sha` et `version` remplacés ; le reste
# du manifeste (Grès compris) gardé tel quel.
{
  echo "# Révisions posées par outils/cle-recente.sh ($mode), jamais commitées."
  printf '%s' "$pins" | awk '
    NR == FNR { sha[$1] = $2; version[$1] = $3; next }
    /^\[\[dependance\]\]/ { name = "" }
    /^nom *= *"/ { split($0, part, "\""); name = part[2] }
    /^sha *= *"/ && (name in sha) { print "sha = \"" sha[name] "\""; next }
    /^version *= *"/ && (name in sha) { print "version = \"" version[name] "\""; next }
    { print }
  ' - "$tree/dependances.toml"
} >"$tree/dependances.toml.new"
mv "$tree/dependances.toml.new" "$tree/dependances.toml"

cd "$tree"
outils/freres.sh
resume+="$("$root/outils/gres-utilise.sh" "$tree" "$gres_latest")"$'\n'
printf '%s' "$resume" | sed -n '/^  gres /,$p'
# Galet prend des crates de Basalte et de Jaspe par git, les services de
# Quartz et d'Ardoise prennent Grès, le verrou de Basalte porte une crate de
# crates.io (`rustc-std-workspace-core`, jamais construite ici) : la
# construction de l'assemblage est hors ligne, on les cherche avant.
cargo fetch -q --locked --manifest-path freres/basalte/Cargo.toml
cargo fetch -q --locked --manifest-path freres/galet/Cargo.toml
cargo fetch -q --locked --manifest-path freres/quartz/services/Cargo.toml
cargo fetch -q --locked --manifest-path freres/ardoise/services/Cargo.toml
cargo fetch -q --locked --manifest-path freres/opale/silex/Cargo.toml
# Le Cargo.lock de Silex note la version de chaque brique : il est recalculé
# ici dans l'arbre d'essai seulement (jamais commité), puis ses dépendances
# git (Grès, pour l'outil d'assemblage) sont cherchées.
cargo metadata -q --format-version 1 >/dev/null
cargo fetch -q

# 3. Construction de la clé.
rm -rf "$out"
nice cargo xtask cle --out "$out" ${micrologiciels[@]+"${micrologiciels[@]}"}
(cd "$out" && sha256sum -c --quiet SHA256SUMS)

# 4. Essai : la clé démarre-t-elle jusqu'au bureau ?
if ((essai)); then
  echo "Essai sous QEMU (scénario bureau)…"
  if ! timeout 900 nice cargo xtask test bureau; then
    echo "ÉCHEC : cette combinaison ne démarre pas jusqu'au bureau ; clé gardée dans $out, mais rien n'est écrit sur la clé USB." >&2
    exit 1
  fi
fi

# 5. Clé USB.
if ((usb)); then
  dev=$(lsblk -nrpo NAME,LABEL | awk '$2=="SILEX"{print $1; exit}')
  [[ -n $dev ]] || { echo "aucune clé USB d'étiquette SILEX branchée" >&2; exit 1; }
  mnt=$(lsblk -nro MOUNTPOINTS "$dev" | head -1)
  if [[ -z $mnt ]]; then
    udisksctl mount -b "$dev" >/dev/null
    mnt=$(lsblk -nro MOUNTPOINTS "$dev" | head -1)
  fi
  [[ -n $mnt && -d $mnt ]] || { echo "clé $dev non montée" >&2; exit 1; }
  rm -rf "$mnt/EFI" "$mnt/silex" "$mnt/LISEZMOI.md" "$mnt/SHA256SUMS"
  cp -r "$out"/. "$mnt"/
  sync
  (cd "$mnt" && sha256sum -c --quiet SHA256SUMS)
  cmp -s "$mnt/SHA256SUMS" "$out/SHA256SUMS"
  udisksctl unmount -b "$dev" >/dev/null
  echo "Clé USB $dev écrite, sommes vérifiées, démontée."
fi

echo "Clé prête : $out"
echo "Briques retenues ($mode) :"
printf '%s' "$resume"
