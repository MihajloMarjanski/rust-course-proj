#!/bin/bash

RUNS=20
total_us=0

for i in $(seq 1 $RUNS); do
    # Get the last line of output (time value)
    time_str=$(cargo run --quiet -- 12 | tail -n 1)

    # Extract numeric part and unit
    number=$(echo "$time_str" | grep -oE '[0-9]+(\.[0-9]+)?')
    unit=$(echo "$time_str" | grep -oE '(ns|µs|ms|s)$')

    # Convert to microseconds
    case "$unit" in
        ns)
            # Nanoseconds to microseconds
            time_us=$(echo "scale=3; $number / 1000" | bc)
            ;;
        µs)
            # Already in microseconds
            time_us=$number
            ;;
        ms)
            # Milliseconds to microseconds
            time_us=$(echo "scale=3; $number * 1000" | bc)
            ;;
        s)
            # Milliseconds to microseconds
            time_us=$(echo "scale=3; $number * 1000000" | bc)
            ;;
        *)
            echo "Unknown time unit: '$unit'" >&2
            exit 1
            ;;
    esac

    echo "Run $i: $time_us µs"

    # Accumulate (multiply by 1000 and sum as integers to avoid floating point errors)
    total_us=$(echo "$total_us + $time_us" | bc)
done

# Average
average=$(echo "scale=3; $total_us / $RUNS" | bc)
echo "Average time over $RUNS runs: $average µs"
