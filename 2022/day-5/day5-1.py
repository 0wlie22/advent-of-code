with open('day5.txt') as f:
    line_count = 1
    ship = []  # stack lines
    stack = []

    instructions = []

    for i in f.readlines():
        line = []
        # create array with all stacks
        if line_count < 9:
            ship.append(i)
        # create 2D int array with instructions
        elif line_count > 10:
            line_str = i.split(" ")
            line_move = int(line_str[1])
            line_from = int(line_str[3])
            line_to = int(line_str[5][:-1])
            line.extend((line_move, line_from, line_to))
            instructions.append(line)
        line_count += 1

    # create 2D array with separated stacks
    for j in ship:  # lines
        stack_part = []
        for k in range(1, 34, 4):
            if j[k] == ' ':
                stack_part.append(0)
            else:
                stack_part.append(j[k])
        stack.append(stack_part)
    stack = list(map(list, zip(*stack)))

    # reverse the stack
    reversed_list = []
    for n in range(len(stack)):
        reversed_list_part = []
        for m in range(8, 0, -1):
            item = stack[n][m - 1]
            if item != 0:
                reversed_list_part.append(item)
        reversed_list.append(reversed_list_part)

    # move blocks
    for n in range(0, len(instructions)):
        c_move = instructions[n][0]
        c_from = instructions[n][1] - 1
        c_to = instructions[n][2] - 1
        for c in range(c_move):
            reversed_list[c_to].append(reversed_list[c_from][-1])
            del reversed_list[c_from][-1]

    count = 1
    for cargo in reversed_list:
        print(count, cargo, "\n")
        count += 1
