<div align="center">

<img src="docs/assets/TuxLoop.png" alt="TuxLoop logo" width="200">

<sub> 

TuxLoop logo made in blender by human! 
Tux model not by me. 
Check out original creator below! Support him if you can!

[Tux Model by Andy Cuccaro](https://andycuccaro.gumroad.com/l/rigged-tux)

[Andy Cuccaro's Resume](https://andycuccaro.artstation.com/resume)

</sub>

# TuxLoop !

TuxLoop is a MCD software written in Rust.
One of its main goal is the compatbility with the .Loo/.loo format of [Looping](https://looping.fr/). 

Either save your work as .loo or .json

</div>

>[!WARNING]
> Text written by human. Not the app itself tho. Will maybe change in the future. (Not a promise but would be nice brain exercice to do)

## What works ? 

- MCD, MLD, UML rendering
- LDD Generation
- .loo saving. 
- Reading V4.1 Looping .loo files [Looping V4.1 Blogpost](https://www.developpez.net/forums/d2175217/general-developpement/alm/outils/looping/looping-version-4-1-disponible-retroconception/)  <br> **Note** : Some older versions works. <br> **100% compatbilty is not garanteed.**
- Compatible tools from [Looping](https://looping.fr/)  : Entité, Association, Héritage, Contrainte



## Why not just use Looping with Wine/Proton ? 

Scales weirdly on particular distributions.
Wine compatibily is funky. 
**I still recommend using the original Looping software for professional work** tho, this is a fun experiment I'd like to redo by hands later.


## Known limitations

<u>Tuxloop is an independant compatiblity experiment, as mentioned before, it is NOT replacement for Looping 4.1</u>

List : 
- Some older Looping versions can be parsed, but compatibility depends on the file version and its contents. 
- Tile inaccuraties. (Some title positions and dimensions may differ from original Looping)
- CIF and sous-modèle are not supported.

**Successful parsing, saving, sample round-trips, and A/B tests are regression checks, not proof of 100% compatibility with original Looping.**

### AI models used

Mistral 5 Flash (Mostly), and a mix of Deepseek V4.1 Flash and other models proposed on Mistral vibe.


## Note 
Any changes here (on this readme), WILL be **100% human made** and will remain.