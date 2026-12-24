#!/usr/bin/env bash
# Turns the template into a named project. Run once, right after creating the repository
# from the template; it deletes itself when done.
#
#   scripts/init.sh NAME [--ui tui|none] [--description TEXT] [--owner NAME] [--license SPDX]
#
# NAME          the project's name: lowercase letters, digits and dashes (my-app). The
#               crates in crates/ become NAME-core, NAME-app, NAME (the command line) and,
#               with a UI, NAME-tui-ui and NAME-tui (Rust paths my_app_core ...).
# --ui          tui (default): keep the terminal UI, its design system and its rules;
#               none: a command line or library only, the UI crates and their rules
#               removed (docs/ARCHITECTURE.md §4.1 still says how to add one later).
# --description one line for Cargo.toml and the README.
# --owner       the copyright holder in LICENSE (default: git config user.name).
# --license     an SPDX expression: MIT (default), Apache-2.0, "MIT OR Apache-2.0",
#               GPL-3.0-only, MPL-2.0, ... Set in Cargo.toml and allowed in deny.toml
#               (cargo deny checks the project's own crates too). Anything but MIT leaves
#               LICENSE as a TODO for the license's official text.
#
# It renames the crates everywhere they're named (manifests, code, crates/README.md, the
# crate lists in deploy.yml and test.yml), fills in Cargo.toml's description and
# repository and the LICENSE, writes a project README, removes the template-only sections
# of the docs, and refreshes Cargo.lock. It doesn't commit: review `git status` first.
#
# A library-only project: run it with --ui none, then delete crates/NAME/ and its entries
# in crates/README.md, deploy.yml and test.yml.
set -euo pipefail
cd "$(dirname "$0")/.."

usage() { sed -n '2,27p' "$0" | sed 's/^# \{0,1\}//'; exit "${1:-0}"; }

name="" description="" owner="" license="MIT" ui="tui"
while [ $# -gt 0 ]; do
    case "$1" in
        --ui) ui="${2:?--ui needs a value}"; shift 2 ;;
        --description) description="${2:?--description needs a value}"; shift 2 ;;
        --owner) owner="${2:?--owner needs a value}"; shift 2 ;;
        --license) license="${2:?--license needs a value}"; shift 2 ;;
        -h | --help) usage ;;
        -*) echo "unknown option $1" >&2; usage 2 ;;
        *) [ -z "$name" ] || { echo "one NAME only" >&2; usage 2; }; name="$1"; shift ;;
    esac
done

[ -n "$name" ] || usage 2
[[ "$name" =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] || { echo "NAME must be lowercase letters, digits and single dashes, starting with a letter: $name" >&2; exit 2; }
[ "$name" != skel ] || { echo "NAME must not be the template's placeholder, skel" >&2; exit 2; }
case "$ui" in tui | none) ;; *) echo "--ui must be tui or none: $ui" >&2; exit 2 ;; esac
[ -d crates/skel-core ] || { echo "already initialised (no crates/skel-core/)" >&2; exit 2; }
[[ "$license" =~ ^[A-Za-z0-9.+()\ -]+$ ]] || { echo "--license must be an SPDX expression, like MIT or \"MIT OR Apache-2.0\": $license" >&2; exit 2; }
command -v perl >/dev/null || { echo "perl is needed" >&2; exit 2; }

ident="${name//-/_}"
description="${description:-$name}"
owner="${owner:-$(git config user.name 2>/dev/null || true)}"
owner="${owner:-The $name authors}"
year=$(date +%Y)
repository=""
if remote=$(git remote get-url origin 2>/dev/null); then
    repository=$(sed -E 's#^git@([^:]+):#https://\1/#; s#\.git$##' <<<"$remote")
    # Still pointing at the template itself: leave it for the user to set.
    [[ "$repository" == */rust-template ]] && repository=""
fi

# Every tracked text file but this script and the LICENSE.
text_files() {
    git ls-files | grep -v -e '^scripts/init.sh$' -e '^LICENSE$' | while read -r f; do
        [ -f "$f" ] && grep -Iq . "$f" 2>/dev/null && echo "$f"
    done
}

if [ "$ui" = none ]; then
    echo "==> no UI: removing skel-tui and skel-tui-ui"
    git rm -rq crates/skel-tui crates/skel-tui-ui
    perl -0pi -e 's/^# ui:start\n.*?^# ui:end\n//gms' Cargo.toml
    perl -pi -e 's/^  BINARY_CRATES: .*/  BINARY_CRATES: \x27["skel"]\x27/; s/^  PUBLISH_CRATES: .*/  PUBLISH_CRATES: \x27["skel-core", "skel-app", "skel"]\x27/' .github/workflows/deploy.yml
    perl -pi -e 's/^        package: \[.*\]$/        package: [skel-core, skel-app, skel]/' .github/workflows/test.yml
    # The UI's parts of the docs: <!-- ui:start --> ... <!-- ui:end --> in Markdown, and
    # %% ui:start ... %% ui:end inside mermaid diagrams.
    for f in $(git ls-files '*.md'); do
        perl -0pi -e 's/^[ \t]*<!-- ui:start -->\n.*?^[ \t]*<!-- ui:end -->\n//gms; s/^[ \t]*%% ui:start\n.*?^[ \t]*%% ui:end\n//gms' "$f"
    done
fi
# The markers themselves, either way.
perl -ni -e 'print unless /^# ui:(start|end)$/' Cargo.toml
for f in $(git ls-files '*.md'); do
    perl -ni -e 'print unless /^[ \t]*(<!-- ui:(start|end) -->|%% ui:(start|end))$/' "$f"
done

echo "==> crates: $name-core, $name-app, $name$([ "$ui" = tui ] && echo ", $name-tui-ui, $name-tui")"
for dir in crates/skel*; do
    git mv "$dir" "crates/$name${dir#crates/skel}"
done

echo "==> manifests, code, docs and workflows"
# Rust paths and mermaid ids (skel_core), then the names (skel, skel-core ...).
mapfile -t files < <(text_files)
NAME="$name" IDENT="$ident" perl -pi -e 's/(?<=CARGO_BIN_EXE_)skel\b/$ENV{NAME}/g; s/\bskel_/$ENV{IDENT}_/g; s/\bskel\b/$ENV{NAME}/g' "${files[@]}"
perl -pi -e 's/^  # TODO: configure your crates \(dependency order for publishing\)$/  # Crates to build, and to publish in dependency order./' .github/workflows/deploy.yml
perl -pi -e 's/^        # TODO: add your crates here$/        # The crates to report coverage for./' .github/workflows/test.yml

echo "==> Cargo.toml metadata"
desc_toml=${description//\\/\\\\}
desc_toml=${desc_toml//\"/\\\"}
DESC="$desc_toml" REPO="$repository" LICENSE_EXPR="$license" perl -pi -e '
    s/^description = .*/description = "$ENV{DESC}"/;
    s/^repository = .*/repository = "$ENV{REPO}"/;
    s/^license = .*/license = "$ENV{LICENSE_EXPR}"/;
' Cargo.toml

echo "==> LICENSE ($license)"
if [ "$license" = MIT ]; then
    YEAR="$year" OWNER="$owner" perl -pi -e 's/<YEAR>/$ENV{YEAR}/; s/<OWNER>/$ENV{OWNER}/' LICENSE
else
    echo "TODO: replace this file with the full text of $license, copyright $year $owner." > LICENSE
    echo "warning: LICENSE needs the official text of $license (see the SPDX license list);" >&2
    [[ "$license" == *" OR "* ]] && echo "         for a choice of licenses, the Rust convention is one file each (LICENSE-MIT, LICENSE-APACHE)." >&2
fi
# Each license in the expression (split on OR/AND; "X WITH Y" stays whole) must be allowed,
# since cargo deny checks the workspace's own crates too.
perl -e '
    my $expr = shift; $expr =~ s/[()]/ /g;
    my @ids = grep { length } map { s/^\s+|\s+$//gr } split /\s+(?:OR|AND)\s+/, $expr;
    local $/; open my $fh, "<", "deny.toml" or die; my $toml = <$fh>; close $fh;
    for my $id (@ids) {
        next if $toml =~ /^\s*"\Q$id\E",\s*$/m;
        $toml =~ s/^(allow = \[\n)/$1    "$id",\n/m or die "no allow list in deny.toml\n";
        print "    allowed in deny.toml: $id\n";
    }
    open $fh, ">", "deny.toml" or die; print $fh $toml;
' "$license"

echo "==> README.md"
if [ "$ui" = tui ]; then
    install="cargo install --path crates/$name
cargo install --path crates/$name-tui"
    usage_lines="$name --help
$name-tui           # the terminal UI"
else
    install="cargo install --path crates/$name"
    usage_lines="$name --help"
fi
cat > README.md <<README
# $name

$description

## Install

\`\`\`sh
$install
\`\`\`

## Usage

\`\`\`sh
$usage_lines
\`\`\`

## Development

\`\`\`sh
scripts/gates.sh       # every check CI runs: fmt, typos, crate rules, deny, clippy and tests x3, docs
scripts/gates.sh quick # fmt, clippy and tests at the default level only
scripts/stress.sh 20   # every test binary 20 times in parallel
\`\`\`

[\`docs/ARCHITECTURE.md\`](docs/ARCHITECTURE.md) describes the layout and the rules;
[\`crates/README.md\`](crates/README.md) the crates and what each may depend on.

## License

$license, see [LICENSE](LICENSE).
README

echo "==> template-only parts"
# Markdown sections between <!-- template:start --> and <!-- template:end -->.
for f in $(git ls-files '*.md'); do
    perl -0pi -e 's/<!-- template:start -->.*?<!-- template:end -->\n?//gs; s/\n{3,}/\n\n/g' "$f"
done
git rm -q scripts/init.sh

echo "==> Cargo.lock, formatting"
cargo update --workspace --quiet
cargo fmt --all

if leftovers=$(git grep -n -E -e '\bskel(\b|_)' -e 'ui:(start|end)' -- . ':!scripts/init.sh'); then
    echo "warning: the template's placeholders are still here:" >&2
    echo "$leftovers" >&2
fi

echo
echo "Done. Next: review \`git status\`, run scripts/gates.sh quick, and commit."
