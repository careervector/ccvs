#!/usr/bin/env bash
# One round of the style loop: render the selected leaves, commit and push the renders, build
# the showcase site and deploy it to ccvs.corbet.ch.
#
# Usage: .agent/site/publish.sh [filter ...]   (filters as in examples/render.rs: modern/blue, ...)
#
# It publishes only committed work: commit the style change first; the script refuses a tree with
# uncommitted tracked changes, then commits the renders it makes itself, so the deployed site is
# always one commit on main.
#
# Where the site is declared: the Worker `ccvs` and its custom domain ccvs.corbet.ch are declared
# by the wrangler.toml that .agent/site/build.mjs generates; the nested names
# (<style>.ccvs.corbet.ch, *.<style>.ccvs.corbet.ch) are DNS records in infra
# cloud/tofu/cf-fra (edge_names) served by the Frankfurt edge (workloads brh-fra-k8s/edge,
# certificate ccvs-edge).
#
# The leaves read the owner's profile and signature from inputs/ (git-ignored, kept outside the
# repository's history); copy them from the owner's CareerVector workspace (inputs/profile.toml,
# inputs/assets/images/signatures/signature.png) before the first round.
#
# CCVS_DEPLOY_SECRETS names the sops file holding careervector_workers_deploy_token and account_id.
set -euo pipefail
: "${CCVS_DEPLOY_SECRETS:?set it to the sops file holding the deploy token and account id}"
repo="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"

[[ -f inputs/profile.toml ]] || { echo "inputs/profile.toml is missing (see the header of this script)" >&2; exit 2; }
if [[ -n "$(git status --porcelain --untracked-files=no)" ]]; then
  echo "uncommitted changes: commit the style change first, then publish" >&2
  git status --short --untracked-files=no >&2
  exit 2
fi

cargo run --quiet --release --example render -- "$@"

if [[ -n "$(git status --porcelain -- outputs)" ]]; then
  git add -- outputs
  git commit --quiet -m "showcase: render ${*:-all leaves}"
fi
git push --quiet origin HEAD:main

node .agent/site/build.mjs
token="$(sops --decrypt "$CCVS_DEPLOY_SECRETS" | yq -r '.careervector_workers_deploy_token')"
account="$(sops --decrypt "$CCVS_DEPLOY_SECRETS" | yq -r '.account_id')"
(cd target/site && CLOUDFLARE_API_TOKEN="$token" CLOUDFLARE_ACCOUNT_ID="$account" wrangler deploy)
echo "live: https://ccvs.corbet.ch/compare/ ($(git rev-parse --short HEAD); every Cloudflare location within about a minute)"
