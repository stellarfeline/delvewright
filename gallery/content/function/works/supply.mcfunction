# What the works hands the party and what it makes there, each read as the story's own effect would be.
give @a minecraft:arrow 8
give @a minecraft:amethyst_shard 1
effect give @a minecraft:haste 30 0
summon minecraft:lightning_bolt {{pos:anchor/works-rod}}
summon minecraft:marker {{pos:anchor/works-moth}} {Tags:["works_moth"]}
summon minecraft:oak_boat {{pos:anchor/works-pen}}
summon minecraft:arrow {{pos:anchor/works-spring}}
# Behind a test the engine does not read: a slowing and a second bolt that may come at any time.
execute if entity @a run effect give @a minecraft:slowness 3 0
execute if entity @a run summon minecraft:lightning_bolt {{pos:anchor/works-rod}}
