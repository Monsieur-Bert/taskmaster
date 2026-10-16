```bash
export LIBVIRT_DEFAULT_URI=qemu:///session
virsh -c qemu:///session

## DL ALPINE
wget https://cloud.debian.org/images/cloud/trixie/20250806-2196/debian-13-generic-amd64-20250806-2196.qcow2
# wget https://cloud.debian.org/images/cloud/trixie/20250806-2196/SHA512SUMS

## COMPARE SHAbasic
SHA512_DL=$(sha512sum resources/debian-13-generic-amd64-20250806-2196.qcow2 | awk {'print $1'})
SHA512=$(cat resources/SHA512SUMS | grep debian-13-generic-amd64-20250806-2196.qcow2 | awk {'print $1'})

if [ "$SHA512_DL" = "$SHA512" ]; then
    echo "Strings are equal."
else
    echo "Strings are not equal."
fi


## Lancement VM avec cloud-init par défaut
virt-install --connect qemu:///session --name debianTrixie \
  --osinfo debian13 \
  --memory 2048 \
  --vcpus 2 \
  --disk size=5,backing_store=/home/antauber/Projects/Post_CC/taskmaster/devenv_generator/resources/debian-13-generic-amd64-20250806-2196.qcow2 \
  --import --cloud-init user-data=user-data.yaml,meta-data=meta-data.yaml \
  --graphics vnc \
  --qemu-commandline="-netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22 -device virtio-net-pci,netdev=net0" \
  --network none

## Suppression de la VM
virsh --connect qemu:///session shutdown test-vm
virsh --connect qemu:///session undefine test-vm

## Regarder les interfaces réseaux de la VM
virsh --connect qemu:///session domiflist test-vm

## Connection ssh
ssh -p 2222 taskmaster@127.0.0.1

## Reset la clef ssh si changement d'instance
ssh-keygen -f "/home/antauber/.ssh/known_hosts" -R "[127.0.0.1]:2222"


```
## DoD

- [ ] VM Generation scripts
	- [ ] DL content and check shasum
	- [ ] Build the vm with `virt-install`
- [ ] Configuration
	- [ ] Required packages
	- [ ] Build GO dev env
- [ ] Documentation
	- [ ] Scripts usage
	- [ ] Sources and reflexion
	- [ ] Debug help and command
	- [ ] Prerequisites