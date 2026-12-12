\# Restaurant Customers – Algorithm Interpretation



\## 1. Problem Understanding



The goal is to find the maximum number of customers present in a restaurant at the same time.



Each customer has an arrival time and a leaving time. All arrival and leaving times are distinct.



\## 2. Algorithm 1 – Sorting + Sweep Line



This algorithm creates two events for each customer:



\- Arrival event: +1 customer

\- Departure event: -1 customer



All events are sorted by time. The current customer count is updated for every event, and the maximum count is recorded.



\## 3. Algorithm 2 – Two Pointers



This algorithm stores arrival and departure times in separate arrays.



Both arrays are sorted. Two pointers process the next arrival or departure event:



\- If the next arrival happens first, increase the current count.

\- Otherwise, decrease the current count.



The maximum customer count is updated whenever a customer arrives.



\## 4. Complexity Analysis



Both algorithms have the following theoretical complexity:



| Measurement | Sweep Line | Two Pointers |

|---|---|---|

| Time Complexity | O(n log n) | O(n log n) |

| Space Complexity | O(n) | O(n) |



Sorting dominates the time complexity. Both algorithms use additional arrays containing up to 2n events or n arrival and n departure times.



\## 5. Benchmark Interpretation



The benchmark showed that Two Pointers was faster in all tested input sizes.



For 200,000 customers:



\- Sweep Line: 461.838 ms

\- Two Pointers: 36.9341 ms



The Two Pointers implementation was approximately 12.5 times faster in this particular benchmark.



Although both algorithms have the same theoretical time complexity, their practical performance differs because of implementation details, sorting operations, memory allocations, and memory access patterns.



\## 6. Memory and Cache Considerations



Both implementations require O(n) additional memory.



The Sweep Line algorithm creates one combined event vector containing 2n entries.



The Two Pointers algorithm creates two separate vectors containing n entries each.



Both approaches allocate memory and sort their data. The actual memory consumption can also include vector capacity and allocator overhead.



The benchmark did not directly measure CPU cache hits or misses. Sorting and sequential traversal may interact differently with CPU caches, but no specific cache-performance conclusion can be made without hardware-level measurements.



\## 7. Correctness and Testing



Six integration tests passed.



The tests covered:



\- Example input

\- One customer

\- Non-overlapping customers

\- Fully overlapping customers

\- Unsorted input

\- Agreement between both algorithms



All arrival and departure times in the problem are distinct. Therefore, processing events in sorted order does not require special handling for equal timestamps.



\## 8. Critical Evaluation



The benchmark indicates that Two Pointers performed better on the generated test data.



However, benchmark results depend on the machine, compiler optimizations, input distribution, and implementation details.



The result should not be interpreted as proof that Two Pointers is always faster. Both algorithms have the same asymptotic time and space complexity.



Further experiments with different input distributions and direct hardware cache measurements could provide additional information.



\## 9. Conclusion



Both algorithms correctly solve the Restaurant Customers problem.



The Two Pointers implementation was faster in the measured experiments, while both approaches have O(n log n) time complexity and O(n) additional space complexity.



This project demonstrates that algorithms with the same theoretical complexity can have different practical performance.

