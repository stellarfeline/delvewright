# The works dressed by the campaign's own lines, each a plain line run once the party walks in: every form a line that writes blocks is read in.
setblock {{pos:anchor/works-gate}} minecraft:oak_fence_gate[facing=south,in_wall=false,open=true,powered=false]
setblock {{pos:anchor/works-urn}} minecraft:flower_pot
setblock {{pos:anchor/works-urn}} minecraft:potted_fern keep
execute positioned {{pos:anchor/works-urn}} run setblock ~ ~-1 ~ minecraft:chiseled_deepslate
fill {{box:anchor/works-dais}} minecraft:deepslate_tiles
fill {{box:anchor/works-dais}} minecraft:cracked_deepslate_tiles replace minecraft:deepslate_tiles
execute positioned {{pos:anchor/works-urn}} run clone {{box:anchor/works-dais}} ~-6 ~-1 ~
fill {{box:anchor/works-cage}} minecraft:glass outline
setblock {{pos:anchor/works-spring}} minecraft:water
setblock {{pos:anchor/works-sand}} minecraft:sand
# A line behind a test the engine does not read: it may fire or not, at any time.
execute if entity @a[{{within:area/long-hall}}] run setblock {{pos:anchor/works-urn}} minecraft:potted_poppy
