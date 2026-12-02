# Every quarter second, whoever the east pit has caught takes fire damage.
execute as {{caught:lethal/east-pit}} run damage @s 4 minecraft:on_fire
schedule function {{own:hazard/scorch}} 5t replace
