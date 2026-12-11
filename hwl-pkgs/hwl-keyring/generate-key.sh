#!/bin/sh
# HWL OS — generowanie klucza podpisującego repo [hwl].
# Uruchamiasz RAZ, na swojej maszynie. Klucz prywatny ZOSTAJE u Ciebie.
set -eu

UID_STRING="${HWL_GPG_UID:-HWL OS Repository Signing <dev@hartwell-labs.pl>}"
KEY_DAYS="${HWL_GPG_DAYS:-3650}"

cd "$(dirname "$0")"

if gpg --list-secret-keys "$UID_STRING" >/dev/null 2>&1; then
    echo "Klucz już istnieje dla: $UID_STRING"
else
    echo "Generuję klucz Ed25519 dla: $UID_STRING"
    gpg --batch --quick-gen-key "$UID_STRING" ed25519 sign "$KEY_DAYS"
fi

FPR=$(gpg --list-keys --with-colons "$UID_STRING" | awk -F: '/^fpr/{print $10; exit}')
echo "Fingerprint: $FPR"

gpg --export --armor "$FPR" > hwl-os.gpg
printf '%s\n' "$FPR" > hwl-os-trusted
: > hwl-os-revoked

echo
echo "Zapisano: hwl-os.gpg, hwl-os-trusted, hwl-os-revoked"
echo
echo "UWAGA: klucz prywatny NIE jest eksportowany. Do podpisywania repo w CI"
echo "potrzebny bedzie dedykowany podklucz z haslem trzymanym w sekretach"
echo "GitHub Actions (HWL_REPO_GPG_KEY + HWL_REPO_GPG_PASSPHRASE)."
