# The works dressed by the campaign's own lines, each a plain line run once the party walks in: every form a line that writes blocks is read in.
setblock {{pos:anchor/works-gate}} minecraft:oak_fence_gate[facing=south,in_wall=false,open=true,powered=false]
setblock {{pos:anchor/works-urn}} minecraft:flower_pot
setblock {{pos:anchor/works-urn}} minecraft:potted_fern keep
execute positioned {{pos:anchor/works-urn}} run setblock ~ ~-1 ~ minecraft:chiseled_deepslate
fill {{pos:anchor/works-dais-a}} {{pos:anchor/works-dais-b}} minecraft:gray_carpet
fill {{pos:anchor/works-dais-a}} {{pos:anchor/works-dais-b}} minecraft:moss_carpet replace minecraft:gray_carpet
execute positioned {{pos:anchor/works-urn}} run clone {{pos:anchor/works-dais-a}} {{pos:anchor/works-dais-b}} ~-6 ~ ~
fill {{pos:anchor/works-cage-a}} {{pos:anchor/works-cage-b}} minecraft:glass outline
setblock {{pos:anchor/works-spring}} minecraft:water
setblock {{pos:anchor/works-sand}} minecraft:sand
# A line behind a test the engine does not read: it may fire or not, at any time.
execute if entity @a[{{within:area/long-hall}}] run setblock {{pos:anchor/works-urn}} minecraft:potted_poppy
