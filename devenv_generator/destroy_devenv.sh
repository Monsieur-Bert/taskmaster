#!/usr/bin/env bash
# Stop and delete the VM created by build-vm.sh, then reset its SSH host key.
# The base image in resources/ is kept.
set -euo pipefail

VM="debianTrixie"
URI="qemu:///session"
SSH_PORT=2222

# Force off (fails harmlessly if the VM is already stopped)
virsh --connect "$URI" destroy "$VM" || true

# Remove the VM definition and its overlay disk
virsh --connect "$URI" undefine "$VM" --remove-all-storage

# A new instance gets new SSH host keys: forget the old one
# (ssh-keygen fails if known_hosts does not exist yet, which is harmless here)
ssh-keygen -R "[127.0.0.1]:$SSH_PORT" || true

echo "VM '$VM' deleted."
