#!/usr/bin/env bash
# Download the Debian 13 cloud image (if missing), verify it against
# resources/SHA512SUMS, then create the VM with virt-install.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RES="$ROOT/resources"
CONF="$ROOT/config"

URL="https://cloud.debian.org/images/cloud/trixie/20250806-2196"
IMG="debian-13-generic-amd64-20250806-2196.qcow2"
VM="debianTrixie"
OS="debian13"
URI="qemu:///session"
SSH_PORT=2222

# 1. Download the image only if it is not already there
[[ -f "$RES/$IMG" ]] || wget -P "$RES" "$URL/$IMG"

# 2. Verify it (the script aborts if the checksum does not match)
(cd "$RES" && awk -v f="$IMG" '$2 == f' SHA512SUMS | sha512sum --check -)

# 3. Create the VM
virt-install --connect "$URI" --name "$VM" \
  --osinfo "$OS" \
  --memory 2048 \
  --vcpus 2 \
  --disk "size=5,backing_store=$RES/$IMG" \
  --import --cloud-init "user-data=$CONF/user-data.yaml,meta-data=$CONF/meta-data.yaml" \
  --graphics vnc \
  --network none \
  --qemu-commandline="-netdev user,id=net0,hostfwd=tcp:127.0.0.1:$SSH_PORT-:22 -device virtio-net-pci,netdev=net0"

echo "VM '$VM' created. Connect with: ssh -p $SSH_PORT taskmaster@127.0.0.1"
