English · [简体中文](README.zh-CN.md)

# Campaigns built with Delvewright

Every delve here was built with Delvewright, and a bot played each one to the end before it was released. Click a title to walk through it in the order you play it (spoilers, except for Hometide). To host one, run the command under it: `EULA=TRUE` says you accept the [Minecraft EULA](https://aka.ms/MinecraftEULA), and players join your machine's address from Minecraft Java 1.21.11. [Back to the front page](../../README.md).

## [Hometide](hometide/README.md)

[![Hometide: Kelderby from the water, its castle on the mountain and its lighthouse on the point](hometide/banner.jpg)](hometide/README.md)

Two to three hours for one to four guests, with nothing to bring. The harbour town of Kelderby keeps Hometide once a year, and this year it's short of hands. Hang the lamps, haul the wine, put an edge on the old weapons, and when you're done, come up to the long table. The whole town is waiting for you to start. There are a lot of dishes. The main course comes last.

```sh
docker run -e EULA=TRUE -p 25565:25565 ghcr.io/stellarfeline/delve-hometide:latest
```

## [Vesperhold](vesperhold/README.md)

[![Vesperhold: the whole hold on its crag from high in the south-west, the causeway running down to the wayside shrine](vesperhold/01-hero-whole-map-southwest.jpg)](vesperhold/README.md)

A souls-like castle for one to four hired blades, about an hour long. The bell of a Gothic hold on a crag has been silent for ten years, its gates are shut, and its guards keep a watch they no longer understand; you climb from a fire at the foot of the causeway to the throne, fighting all the way. Four classes to choose from.

```sh
docker run -e EULA=TRUE -p 25565:25565 ghcr.io/stellarfeline/delve-vesperhold:latest
```

## [The Treehouse Camp](the-treehouse-camp/README.md)

[![The Treehouse Camp: four giant trees with houses round their trunks and rope bridges between them, seen from high in the east-north-east, looking toward the setting sun](the-treehouse-camp/01-hero-whole-map-east-northeast.jpg)](the-treehouse-camp/README.md)

A gentle walk and climb for one to four guests, under half an hour, with nothing hostile in it. A forest clan lives in houses built round four giant trees, joined by rope bridges and rope ladders; on Lantern Night you fetch a lantern and its oil from two houses, carry it up the tallest tree, and watch the whole camp light up below you.

```sh
docker run -e EULA=TRUE -p 25565:25565 ghcr.io/stellarfeline/delve-the-treehouse-camp:latest
```

## [Doune Castle: A Guided Tour](doune/README.md)

[![Doune Castle as Delvewright built it, seen from the north-east across its approach](doune/01-hero-castle-northeast.jpg)](doune/README.md)

A walk through a real fourteenth-century Scottish castle with a guide who knows it, about thirty-five minutes, no combat. Nine stops from the gatehouse to the wall-walk, and you may wander off the tour from the first minute.

```sh
docker run -e EULA=TRUE -p 25565:25565 ghcr.io/stellarfeline/delve-doune-castle-tour:latest
```

---

These are renders of original content built by the engine, shown with Minecraft's textures, and shared under [Mojang's usage guidelines](https://www.minecraft.net/en-us/usage-guidelines) for screenshots.
