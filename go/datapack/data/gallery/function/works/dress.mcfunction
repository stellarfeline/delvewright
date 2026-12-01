# The works dressed by the campaign's own lines, each a plain line run once the party walks in: every form a line that writes blocks is read in.
setblock 517 65 164 minecraft:oak_fence_gate[facing=south,in_wall=false,open=true,powered=false]
setblock 520 65 166 minecraft:flower_pot
setblock 520 65 166 minecraft:potted_fern keep
execute positioned 520 65 166 run setblock ~ ~-1 ~ minecraft:chiseled_deepslate
fill 518 65 166 519 65 167 minecraft:gray_carpet
fill 518 65 166 519 65 167 minecraft:moss_carpet replace minecraft:gray_carpet
execute positioned 520 65 166 run clone 518 65 166 519 65 167 ~-6 ~ ~
fill 519 65 185 521 67 187 minecraft:glass outline
setblock 514 65 175 minecraft:water
setblock 520 67 178 minecraft:sand
# A line behind a test the engine does not read: it may fire or not, at any time.
execute if entity @a[x=512,dx=10,y=64,dy=6,z=0,dz=206] run setblock 520 65 166 minecraft:potted_poppy
