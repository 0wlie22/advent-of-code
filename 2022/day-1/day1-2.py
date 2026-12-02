with open('day1.txt') as f:
    s = 0
    elves = []
    for i in f.readlines():
        if i == '\n':
            elves.append(s)
            s = 0
        else:
            s += int(i.rstrip())

sum_max = sum(sorted(elves)[-3:])
print(sum_max)



