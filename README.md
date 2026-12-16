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