execute if score #trapgate_wire dw.sys matches 1 unless score #party dw.f_read_the_label matches 1 run function gallery:trap_gate_off_wire
execute if score #trapgate_wire dw.sys matches 1 if score #party dw.f_hall_sealed matches 1 run function gallery:trap_gate_off_wire
execute if score #trapgate_wire dw.sys matches 1 if score #party dw.s_labels_read matches 99 run function gallery:trap_gate_off_wire
execute if score #trapgate_wire dw.sys matches 1 if score #party dw.f_hall_sealed matches 1 run function gallery:trap_gate_off_wire
execute unless score #trapgate_wire dw.sys matches 1 if score #party dw.f_read_the_label matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.s_labels_read matches 99 unless score #party dw.f_hall_sealed matches 1 run function gallery:trap_gate_on_wire
