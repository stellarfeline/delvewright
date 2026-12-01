#> The Gallery: party datum `state/bounty` stands on the sidebar as the party's one line, and the line follows a party change (spec-0076)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
execute store success score #sd_same dw.sys if score dw.party dw.s_bounty = #party dw.s_bounty
assert score #sd_same dw.sys matches 1
scoreboard players add #party dw.s_bounty 7
execute store success score #sd_same dw.sys if score dw.party dw.s_bounty = #party dw.s_bounty
assert score #sd_same dw.sys matches 0
execute unless score #party dw.s_bounty = #party dw.sh_bounty run function gallery:st_show_bounty
execute store success score #sd_same dw.sys if score dw.party dw.s_bounty = #party dw.s_bounty
assert score #sd_same dw.sys matches 1
scoreboard players remove #party dw.s_bounty 7
execute unless score #party dw.s_bounty = #party dw.sh_bounty run function gallery:st_show_bounty
execute store success score #sd_same dw.sys if score dw.party dw.s_bounty = #party dw.s_bounty
assert score #sd_same dw.sys matches 1
