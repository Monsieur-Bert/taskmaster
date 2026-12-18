# Taskmaster
> Daemon de gestion des tâches, doté de fonctionnalités similaires à celles de supervisor.

## Génération de l'environnement de development
- La (section du wiki)[https://github.com/Monsieur-Bert/taskmaster/wiki/0-Infrastructure-et-environnement-de-Dev] détaille la procédure dédiée
- Une fois connecté à la VM,
  - enregister la clef `~/.ssh/id_ed25519.pub` au compte GitHub,
  - configurer son compte,cloner le projet et installer les configuration de pre-commit avec:
    ```bash
    git config --global user.name "<change_me>" && \
    git config --global user.email "<change_me>" && \
    git clone git@github.com:Monsieur-Bert/taskmaster.git && \
    cd taskmaster && \
    pre-commit install
    ```
- Se connecter à la VM avec l'outil de son choix, comme *vs-code remote-ssh*

## Obtenir la documentation des Crates
- Depuis le dossier du proje de la machine Virtuelle:
```bash
cargo doc
python3 -m http.server 8000 --directory target/doc
```
- Faire un port forwarding vers l'hôte:
    - Dans *vs-code*: `Terminal > New Terminal > Ports > Add Port`,
    - Spécifier le port ouvert dans la VM `8000`, qui va automatiquement configurer une "forward address" sur le même port de l'hôte. (modifiable selon les ports disponibles de la machine hôte)
- La documentation du projet est aller disponibel sur l'hôte à l'adresse `http://localhost:8000/` depuis un naviguateur