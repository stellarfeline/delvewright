scoreboard players set #pst_trig_strike_the_hearth dw.sys 0
execute unless score #trig_strike_the_hearth dw.sys matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.f_muster_cleared matches 1 if score #party dw.s_labels_read matches 0 run scoreboard players set #pst_trig_strike_the_hearth dw.sys 1
execute if score #trig_strike_the_hearth dw.sys matches 1 run scoreboard players set #pst_trig_strike_the_hearth dw.sys 2
