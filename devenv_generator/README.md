# Debian 13 development VM generator

> A single script, `build-vm.sh`, that creates a Debian 13 ("trixie") virtual machine without root privileges on the host, using the official cloud image, libvirt (session mode) and cloud-init.

This choice comes from the restrictions of the school environment (no administrator rights). It is also a good compromise, because the same setup works on both personal machines and school machines.

## Prerequisites

**Tools:**
- `virt-install`,
- `virsh`,
- QEMU/KVM with a libvirt session daemon,
- several bash tools (`wget`, `sha512sum`, `awk`, `ssh`).

The user must be able to access `/dev/kvm`. Package names vary by distribution (on Debian/Ubuntu, `virtinst` provides `virt-install` [3]).

**QEMU session connection:**
- The script targets `qemu:///session`: libvirt and QEMU run as your own user, without root privileges [4].
- This session connection can be created from Virtual Machine Manager (virt-manager).

## Usage

```bash
./build-vm.sh
ssh -p 2222 taskmaster@127.0.0.1
```

What the script does, in order:
1. Downloads the image into `resources/` if it is not already there.
2. Checks it against `resources/SHA512SUMS`. A mismatch aborts the script before any VM is created (`set -e` + `pipefail`).
3. Runs `virt-install` with a qcow2 overlay (`backing_store`), cloud-init data from `config/`, VNC graphics, and a user-mode network that forwards `127.0.0.1:2222` to port 22 of the guest.


## Debug help

```bash
virsh --connect qemu:///session list --all               # known VMs and their state
virsh --connect qemu:///session domiflist debianTrixie   # network interfaces
virsh --connect qemu:///session domdisplay debianTrixie  # VNC address (to see the console)
ss -ltn | grep 2222                                      # is the forwarded port listening?
ssh -v -p 2222 taskmaster@127.0.0.1                      # verbose SSH
```

Remove the VM and its overlay (the base image is kept), then reset the SSH host key, which changes with each new instance:

```bash
virsh --connect qemu:///session destroy debianTrixie
virsh --connect qemu:///session undefine debianTrixie --remove-all-storage
ssh-keygen -R "[127.0.0.1]:2222"
```

| Symptom | Cause / action |
|---|---|
| `PCI: slot 1 function 0 not available for virtio-vga, in use by virtio-net-pci` | The NIC added via `--qemu-commandline` collides with `virtio-vga`. The script already pins the NIC with `bus=pcie.0,addr=0x1e`; try another free address. |
| `sha512sum ... FAILED` or "no properly formatted checksum lines" | Corrupted download, or the image line is missing from `SHA512SUMS`. Delete the image and re-run, or check `SHA512SUMS`. |
| Domain already exists | Remove it with the commands above (use the VM name set in the script). |
| `--osinfo debian13` rejected | The `osinfo-db` is too old: check `osinfo-query os \| grep -i debian`. |
| SSH refused or times out | The first boot (cloud-init) can take a while; check the console via VNC and `cloud-init status --long` inside the VM. |
| `REMOTE HOST IDENTIFICATION HAS CHANGED` | Run the `ssh-keygen -R` command above. |

## References

1. cloud-init, *NoCloud* datasource: https://docs.cloud-init.io/en/25.1/reference/datasources/nocloud.html
2. Arch Linux Forums, *[SOLVED] virt-install not executing the --cloud-init parameter*: https://bbs.archlinux.org/viewtopic.php?id=308405
3. *virt-install(1)* manual: `man virt-install` (older Debian version: https://manpages.debian.org/buster/virtinst/virt-install.1.en.html)
4. Ubuntu Server documentation, *Libvirt* (session vs system mode): https://ubuntu.com/server/docs/how-to/virtualisation/libvirt/
