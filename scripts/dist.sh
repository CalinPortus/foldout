#!/usr/bin/env bash
# Build the Windows folder: programs, sample atlases, licences.
#
# Usage: scripts/dist.sh [OUTPUT_DIR]
#   OPENAI_MATH  folder with the Lean files of openai/math (its `lean` folder), optional
#   ABC_LEAN     folder with the Lean files of lsernau/abc-lean (its `src` folder), optional
#   MATHLIB      folder of mathlib4, optional
#   Without them, the atlases hold no source text. `scripts/sources.sh` fetches them.
set -euo pipefail
cd "$(dirname "$0")/.."

out=${1:-dist}
target=x86_64-pc-windows-gnu
build=${CARGO_TARGET_DIR:-target}

# The paths of this machine must not end up in the programs.
RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --target "$target"
cargo build --release -p foldout-cli
foldout=$build/release/foldout

mkdir -p "$out/samples" "$out/tools" "$out/licences"
cp "$build/$target/release/foldout-viewer.exe" "$out/"
cp "$build/$target/release/foldout.exe" "$out/tools/"
cp scripts/README.txt scripts/LISEZ-MOI.txt "$out/"
cp LICENSE "$out/licences/foldout-Apache-2.0.txt"
cp THIRD_PARTY.md "$out/licences/THIRD_PARTY.md"
cp extractor/LICENSE-ATLAS "$out/licences/riemann-proof-atlas-MIT.txt"
cp scripts/licences/abc-lean-NOTICE.txt scripts/licences/abc-lean-ATTRIBUTION.md "$out/licences/"
cp crates/foldout-viewer/assets/JuliaMono-LICENSE.txt "$out/licences/JuliaMono-OFL.txt"

# Rust itself and the C runtime linked into the programs.
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$out/licences/rust-standard-library.html"
cp /usr/share/doc/mingw-w64-common/copyright "$out/licences/mingw-w64.txt"

# Crates published without their licence file: text taken from their repository.
upstream() {
    case $1 in
        egui | egui-* | egui_* | eframe | ecolor | emath | epaint) echo egui-MIT.txt ;;
        accesskit_winit) echo accesskit-AUTHORS.txt accesskit-Apache-2.0.txt ;;
        accesskit | accesskit_*) echo accesskit-AUTHORS.txt accesskit-MIT.txt accesskit-chromium.txt ;;
        clipboard-win) echo clipboard-win-BSL-1.0.txt ;;
        profiling) echo profiling-MIT.txt ;;
        spirv) echo spirv-Apache-2.0.txt ;;
    esac
}

# Licence texts of every crate linked into the programs.
registry=${CARGO_HOME:-$HOME/.cargo}/registry/src
crates=$out/licences/rust-crates.txt
: >"$crates"
missing=0
while IFS='|' read -r package licence; do
    read -r name version _ <<<"$package"
    mapfile -d '' -t files < <(find "$registry"/*/"$name-${version#v}" -type f \
        \( -iname '*licen[sc]e*' -o -iname 'copying*' -o -iname 'notice*' -o -iname 'OFL*' -o -iname 'UFL*' \
        -o -iname 'MPL*' -o -iname 'LGPL*' -o -name 'Hack-Regular.txt' -o -name 'egui-icons.txt' \) \
        ! -name '*.rs' -print0 | sort -z)
    if ((${#files[@]} == 0)); then
        for file in $(upstream "$name"); do files+=("scripts/licences/$file"); done
    fi
    if ((${#files[@]} == 0)); then
        echo "no licence text for $name $version" >&2
        missing=1
        continue
    fi
    printf '\n==== %s %s, %s\n' "$name" "${version#v}" "$licence" >>"$crates"
    for file in "${files[@]}"; do
        printf '\n-- %s\n' "$(basename "$file")"
        cat "$file"
    done >>"$crates"
done < <(cargo tree --locked --workspace --target "$target" -e normal --prefix none --format '{p}|{l}' |
    sed 's/ (\*)$//' | grep -v -e '^foldout' -e '^$' | sort -u)
((missing == 0))

for program in "$out/foldout-viewer.exe" "$out/tools/foldout.exe"; do
    if grep -qaF "$HOME" "$program"; then
        echo "$program holds a path of this machine" >&2
        exit 1
    fi
done

# sample NAME SOURCE_DIR URL [import options]
sample() {
    local name=$1 src=$2 url=$3
    shift 3
    "$foldout" import "samples/$name.jsonl.gz" -o "$out/samples/$name.db" \
        ${src:+--src "$src"} --source-url "$url" --source-license Apache-2.0 "$@"
}

openai=https://github.com/openai/math
sample seven-colours "${OPENAI_MATH:-}" "$openai" \
    --title "Seven colours for the plane" \
    --title "fr=Sept couleurs pour le plan" \
    --about "Seven colours are enough to paint every point of the plane so that two points at distance 1 never share a colour." \
    --about "fr=Sept couleurs suffisent pour peindre tous les points du plan sans que deux points à distance 1 aient jamais la même couleur."
sample nine-circle "${OPENAI_MATH:-}" "$openai" \
    --title "Nine points on a circle" \
    --title "fr=Neuf points sur un cercle" \
    --about "Nine well-chosen points of a circle form a figure that can be avoided: there is a number of colours, the same for every dimension, with which space can be coloured so that no copy of the figure, at the same size, has a single colour." \
    --about "fr=Neuf points bien choisis d'un cercle forment une figure que l'on peut éviter : il existe un nombre de couleurs, le même pour toutes les dimensions, avec lequel on peut colorier l'espace sans qu'aucune copie de la figure, à la même taille, soit d'une seule couleur."
sample triangular-covering "${OPENAI_MATH:-}" "$openai" \
    --title "Covering a tetrahedron with cylinders" \
    --title "fr=Recouvrir un tétraèdre par des cylindres" \
    --about "A regular tetrahedron can be covered by finitely many cylinders with triangular bases, whose bases have a total area below half the smallest shadow of the tetrahedron. A conjecture said that this was impossible." \
    --about "fr=On peut recouvrir un tétraèdre régulier par un nombre fini de cylindres à base triangulaire, dont les bases ont une aire totale inférieure à la moitié de la plus petite ombre du tétraèdre. Une conjecture affirmait que c'était impossible."
sample abc "${OPENAI_MATH:-}" "$openai" \
    --title "The abc conjecture, OpenAI proof" \
    --title "fr=La conjecture abc, preuve d'OpenAI" \
    --about "Take two positive whole numbers without a common factor, and their sum c. Multiply together the prime numbers that divide the three numbers, each one once. For every exponent above 1, c is larger than this product raised to that exponent in finitely many cases only. Proof written by an AI and published by OpenAI in December 2026. Checked by computer; to our knowledge, no review by mathematicians was published by 26 December 2026." \
    --about "fr=Prendre deux entiers strictement positifs sans facteur commun, et leur somme c. Multiplier entre eux les nombres premiers qui divisent les trois nombres, chacun une seule fois. Pour tout exposant plus grand que 1, c ne dépasse ce produit élevé à cet exposant que dans un nombre fini de cas. Preuve écrite par une IA et publiée par OpenAI en décembre 2026. Vérifiée par ordinateur ; à notre connaissance, aucune relecture par des spécialistes n'était publiée au 26 décembre 2026."
sample beal "${OPENAI_MATH:-}" "$openai" \
    --title "Beal's conjecture, OpenAI proof" \
    --title "fr=La conjecture de Beal, preuve d'OpenAI" \
    --about "Add two powers of positive whole numbers and get a third power, with every exponent at least 3: then the three numbers share a prime factor. With three equal exponents, this gives Fermat's last theorem. Proof written by an AI and published by OpenAI in December 2026. Checked by computer. It reuses a large part of the abc proof." \
    --about "fr=Additionner deux puissances d'entiers strictement positifs et obtenir une troisième puissance, avec trois exposants d'au moins 3 : alors les trois nombres ont un facteur premier commun. Avec trois exposants égaux, on retrouve le dernier théorème de Fermat. Preuve écrite par une IA et publiée par OpenAI en décembre 2026. Vérifiée par ordinateur. Elle réutilise une grande partie de la preuve d'abc."
sample riemann "${OPENAI_MATH:-}" "$openai" \
    --title "The extended Riemann hypothesis, OpenAI proof" \
    --title "fr=L'hypothèse de Riemann étendue, preuve d'OpenAI" \
    --about "The zeta function is tied to the way prime numbers are spread. Apart from the zeros that are known, -2, -4, -6 and so on, all the points where it is zero lie on a single line, the one of real part 1/2. The proof first shows a wider statement, for a whole family of such functions: this is the extended hypothesis. Proof written by an AI and published by OpenAI. Checked by computer. It shares a large part with the abc proof." \
    --about "fr=La fonction zêta est liée à la répartition des nombres premiers. En dehors des zéros déjà connus, -2, -4, -6 et ainsi de suite, tous les points où elle s'annule sont sur une même droite, celle de partie réelle 1/2. La preuve montre d'abord un énoncé plus large, pour toute une famille de fonctions de ce genre : c'est l'hypothèse étendue. Preuve écrite par une IA et publiée par OpenAI. Vérifiée par ordinateur. Elle a une grande partie en commun avec la preuve d'abc."
abc_lean=https://github.com/lsernau/abc-lean
sample abc-short "${ABC_LEAN:-}" "$abc_lean" \
    --title "The abc conjecture, Alpöge and Claude proof, short edition" \
    --title "fr=La conjecture abc, preuve d'Alpöge et Claude, version courte" \
    --about "Take two positive whole numbers without a common factor, and their sum c. Multiply together the prime numbers that divide the three numbers, each one once. For every exponent above 1, c is at most a constant times this product raised to that exponent. Proof by Alpöge and others with Claude, rewritten shorter by Luke Sernau with Claude. Checked by computer. The repository says that no person has read it in full." \
    --about "fr=Prendre deux entiers strictement positifs sans facteur commun, et leur somme c. Multiplier entre eux les nombres premiers qui divisent les trois nombres, chacun une seule fois. Pour tout exposant plus grand que 1, c est au plus égal à ce produit élevé à cet exposant, multiplié par une constante. Preuve d'Alpöge et d'autres avec Claude, réécrite en plus court par Luke Sernau avec Claude. Vérifiée par ordinateur. Le dépôt précise que personne ne l'a lue en entier."
sample riemann-short "${ABC_LEAN:-}" "$abc_lean" \
    --title "The Riemann hypothesis, Alpöge and Claude proof, short edition" \
    --title "fr=L'hypothèse de Riemann, preuve d'Alpöge et Claude, version courte" \
    --about "The zeta function is tied to the way prime numbers are spread. Apart from the zeros that are known, -2, -4, -6 and so on, all the points where it is zero lie on a single line, the one of real part 1/2. Proof by Alpöge and others with Claude, rewritten shorter by Luke Sernau with Claude. Checked by computer. The repository says that no person has read it in full." \
    --about "fr=La fonction zêta est liée à la répartition des nombres premiers. En dehors des zéros déjà connus, -2, -4, -6 et ainsi de suite, tous les points où elle s'annule sont sur une même droite, celle de partie réelle 1/2. Preuve d'Alpöge et d'autres avec Claude, réécrite en plus court par Luke Sernau avec Claude. Vérifiée par ordinateur. Le dépôt précise que personne ne l'a lue en entier."
sample infinite-primes "${MATHLIB:-}" https://github.com/leanprover-community/mathlib4 \
    --title "Infinitely many primes" \
    --title "fr=Une infinité de nombres premiers" \
    --about "Whatever whole number you choose, some prime number is at least as large: the list of primes never ends." \
    --about "fr=Quel que soit le nombre entier choisi, il existe un nombre premier au moins aussi grand : la liste des nombres premiers ne s'arrête jamais."
