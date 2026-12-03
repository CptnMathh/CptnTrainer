<div align="center">

# 🎮 CptnTrainer

**Un trainer de jeu autonome : injectez, appuyez sur F5, jouez.** 🚀

![Platform](https://img.shields.io/badge/plateforme-Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![Status](https://img.shields.io/badge/statut-WIP-orange?style=for-the-badge)
![Stars](https://img.shields.io/github/stars/VOTRE-PSEUDO/CptnTrainer?style=for-the-badge&color=yellow)
![Issues](https://img.shields.io/github/issues/VOTRE-PSEUDO/CptnTrainer?style=for-the-badge)

⭐ **Si ce projet vous aide, laissez une étoile — ça motive à continuer !** ⭐

</div>

---

## 📑 Sommaire

- [👋 Présentation](#-présentation)
- [⚙️ Comment ça marche](#️-comment-ça-marche)
- [✨ Fonctionnalités](#-fonctionnalités)
- [🚧 Statut](#-statut)
- [💬 Votre avis compte](#-votre-avis-compte)

---

## 👋 Présentation

**CptnTrainer** est un petit injecteur qui charge une DLL de trainer dans n'importe quel `.exe` en cours d'exécution, et ouvre un **menu complet directement dans le jeu**.

| | |
|---|---|
| ✅ | Aucun fichier à modifier |
| ✅ | Aucun dossier de jeu touché |
| ✅ | Rien à installer |

---

## ⚙️ Comment ça marche

1. ▶️ Lancez `trainer.exe`
2. 🖥️ Choisissez l'application en cours d'exécution
   *(seules les fenêtres visibles sont listées : les processus système et d'arrière-plan ne le sont jamais)*
3. 💉 Le trainer injecte `victory_trainer.dll` dans le processus
4. 🎛️ Ouvrez le menu :

| Périphérique | Commande |
|---|---|
| ⌨️ Clavier | **F5** |
| 🎮 Manette | Maintenir **croix directionnelle GAUCHE** pendant 2 secondes |

> [!NOTE]
> 📁 Tout ce que le trainer écrit (réglages, positions sauvegardées, logs) reste dans :
> `%LOCALAPPDATA%\victory\CptnTrainer\`

---

## ✨ Fonctionnalités

### 📋 Menu

- 🧭 Menu complet en jeu : joueur, véhicule, armes, monde, heure, météo, téléportation, divers et réglages
- ⌨️ Navigation clavier : flèches, Entrée, Retour arrière, Suppr
- 🎮 Navigation manette : croix directionnelle + A/B
- 🔓 Menu ouvert, seules ces touches sont captées par le trainer : **le jeu garde tout le reste en direct**

### 🌍 Téléportation

- 🏙️ Villes
- 🃏 Cartes de collection
- 📡 Points de scan WAiNK
- 🚗 Véhicules uniques
- 🛍️ Boutiques de Vice City
- 🥚 Easter eggs

*Des listes de coordonnées intégrées, une entrée par lieu.*

- 💾 Sauvegardez et rechargez votre propre position
- 📍 Téléportez-vous au point de repère de la carte
- ⏩ Avancez d'un bond

### 🧍 Joueur & monde

<details>
<summary><b>🛡️ Joueur</b></summary>

- Mode dieu, soin, armure
- Invisibilité, sans ragdoll, endurance illimitée
- Contrôle du niveau de recherche
- 💰 Argent (cash / banque / ajout / drop)
- 🔫 Armes et munitions

</details>

<details>
<summary><b>🚘 Véhicules</b></summary>

- Apparition de véhicules : voitures, motos, bateaux, avions, camions, urgences, armée
- Mode dieu, boost, carburant / nitro
- Réparation, nettoyage, retournement

</details>

<details>
<summary><b>🌦️ Monde</b></summary>

- 🕐 Heure du jour
- 🌦️ Météo
- 🚫 Pas de trafic / piétons
- 🌙 Gravité lunaire
- … et bien plus encore !

</details>

### 📊 Panneaux (page Affichage)

| Panneau | Description |
|---|---|
| 🖼️ **FPS** | Le vrai taux d'images en jeu, plus celui de la génération d'images quand elle est active |
| 🔍 **CptnTrainer Details** | CPU / GPU / RAM avec utilisation 3D du GPU et VRAM, infos console et build, état upscaler / frame-gen / ray-tracing, résolution de la fenêtre et coût du panneau lui-même. Taille adaptée au contenu, toujours sous le menu |
| 📝 **Logs** | Écrit `CptnTrainer-logs.txt` tant qu'il est activé |
| 📸 **Capture d'écran** | Enregistre la prochaine image en PNG, sans le menu |

---

## 🚧 Statut

> [!WARNING]
> **Projet en cours de développement [WIP].** Certaines fonctions sont expérimentales.

- 🧪 Les éléments marqués **[WIP]** sont des suppositions sur le fonctionnement interne du jeu. Ils peuvent ne rien faire ou, dans de rares cas, **faire planter le jeu** 💥. Tout ce qui est connu pour planter est grisé, mais de nouveaux problèmes restent possibles.
- ➖ Certains panneaux affichent `-` quand le jeu n'expose pas la donnée à un trainer injecté (résolution de scène/sortie, compteurs GPU en direct).

---

## 💬 Votre avis compte

Si quelque chose plante, se comporte bizarrement ou semble anormal, **[ouvrez une issue](../../issues)** 🐛 en décrivant ce que vous avez fait et ce que vous avez vu.

> [!TIP]
> 📄 Joignez vos logs, ils aident énormément :
> `%LOCALAPPDATA%\victory\CptnTrainer\CptnTrainer-logs.txt`

---

<div align="center">

Fait avec ❤️ — bon jeu ! 🕹️

</div>
