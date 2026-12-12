# Restaurant Customers - Algorithm Interpretation

## 1. Problem Understanding

The goal is to find the maximum number of customers present in a restaurant at the same time.

Each customer has an arrival time and a leaving time.

Sample input:

3
5 8
2 4
3 9

Expected output: 2

## 2. Algorithm 1 - Sorting + Sweep Line

This algorithm creates two events for each customer:

- Arrival event: +1 customer
- Departure event: -1 customer

All events are sorted by time. The current customer count is updated for every event, and the maximum count is recorded.

## 3. Algorithm 2 - Two Pointers

This algorithm stores arrival and departure times in separate arrays.

Both arrays are sorted. Two pointers process the next arrival or departure event:

- If the next arrival happens first, increase the current count.
- Otherwise, decrease the current count.

The maximum customer count is updated whenever a customer arrives.

## 4. Complexity Analysis

| Measurement | Sweep Line | Two Pointers |
|---|---|---|
| Time Complexity | O(n log n) | O(n log n) |
| Space Complexity | O(n) | O(n) |

## 5. Benchmark Interpretation

The benchmark used only the supplied CSES sample input containing three customers.

Configuration:
- 5 warm-up iterations
- 7 measurement rounds
- 1,000,000 iterations per round

Results:
- Sweep Line: 164.6125 ms median
- Two Pointers: 84.8008 ms median

Two Pointers was approximately 48.5% faster in this particular benchmark run.

This is a measurement of a very small input. It should not be interpreted as proof that Two Pointers is always faster or that it will have the same advantage on larger inputs.

## 6. Memory and Cache Considerations

Both implementations require O(n) additional memory.

The Sweep Line algorithm creates a combined event vector containing up to 2n entries.

The Two Pointers algorithm creates separate arrival and departure vectors containing n entries each.

The benchmark did not directly measure memory consumption or CPU cache hits and misses. Therefore, no specific memory or cache performance conclusion can be made.

## 7. Correctness and Testing

Both algorithms passed the benchmark's sample correctness check:

- Input: the supplied three-customer sample
- Expected output: 2
- Sweep Line output: 2
- Two Pointers output: 2

This benchmark correctness check is not a replacement for running the complete integration test suite or submitting the solution to CSES.

## 8. Critical Evaluation

Both algorithms have the same theoretical time complexity, O(n log n), and additional space complexity, O(n).

The sample benchmark showed a lower execution time for Two Pointers. However, the input is too small to draw a reliable general performance conclusion.

Further benchmarking with larger and more varied inputs would be necessary to compare their performance.

## 9. Conclusion

Both algorithms produced the correct answer for the supplied sample input.

Two Pointers was faster in this particular benchmark, but the result is limited to the three-customer sample. More testing with larger inputs is needed before making broader performance claims.