# Tree Theory Exercises

**CSES: CSES Problem Set, LC: LeetCode, CF: Codeforces, DM: DMOJ.**

LeetCode yêu cầu dùng struct có sẵn, nên hãy viết lại thuật toán theo format của đề.

## 1. Binary tree

Module `binary_tree`. `from_level_order` nhận đúng format input của LeetCode.

- [ ] [LC 104. Maximum Depth of Binary Tree](https://leetcode.com/problems/maximum-depth-of-binary-tree/)
- [ ] [LC 226. Invert Binary Tree](https://leetcode.com/problems/invert-binary-tree/)
- [ ] [LC 543. Diameter of Binary Tree](https://leetcode.com/problems/diameter-of-binary-tree/)
- [ ] [LC 110. Balanced Binary Tree](https://leetcode.com/problems/balanced-binary-tree/)
- [ ] [CF 115A. Party](https://codeforces.com/problemset/problem/115/A)
- [ ] [CF 580C. Kefa and Park](https://codeforces.com/problemset/problem/580/C)
- [ ] [CSES 1674. Subordinates](https://cses.fi/problemset/task/1674)
- [ ] [CSES 1131. Tree Diameter](https://cses.fi/problemset/task/1131)
- [ ] [LC 102. Binary Tree Level Order Traversal](https://leetcode.com/problems/binary-tree-level-order-traversal/)
- [ ] [LC 105. Construct Binary Tree from Preorder and Inorder Traversal](https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/)
- [ ] [LC 236. Lowest Common Ancestor of a Binary Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/)
- [ ] [CSES 1130. Tree Matching](https://cses.fi/problemset/task/1130)
- [ ] [CSES 1132. Tree Distances I](https://cses.fi/problemset/task/1132)
- [ ] [CSES 1133. Tree Distances II](https://cses.fi/problemset/task/1133)
- [ ] [CSES 1687. Company Queries I](https://cses.fi/problemset/task/1687)
- [ ] [CSES 1688. Company Queries II](https://cses.fi/problemset/task/1688)
- [ ] [CSES 1135. Distance Queries](https://cses.fi/problemset/task/1135)
- [ ] [LC 124. Binary Tree Maximum Path Sum](https://leetcode.com/problems/binary-tree-maximum-path-sum/)
- [ ] [LC 297. Serialize and Deserialize Binary Tree](https://leetcode.com/problems/serialize-and-deserialize-binary-tree/)
- [ ] [CF 161D. Distance in Tree](https://codeforces.com/problemset/problem/161/D)
- [ ] [CSES 1136. Counting Paths](https://cses.fi/problemset/task/1136)
- [ ] [DM Dynamic Tree Test (Easy)](https://dmoj.ca/problem/ds5easy)

## 2. Binary Search Tree

Module `bst`.

- [ ] [LC 700. Search in a Binary Search Tree](https://leetcode.com/problems/search-in-a-binary-search-tree/)
- [ ] [LC 108. Convert Sorted Array to Binary Search Tree](https://leetcode.com/problems/convert-sorted-array-to-binary-search-tree/)
- [ ] [CSES 1091. Concert Tickets](https://cses.fi/problemset/task/1091)
- [ ] [CSES 1073. Towers](https://cses.fi/problemset/task/1073)
- [ ] [LC 701. Insert into a Binary Search Tree](https://leetcode.com/problems/insert-into-a-binary-search-tree/)
- [ ] [LC 450. Delete Node in a BST](https://leetcode.com/problems/delete-node-in-a-bst/)
- [ ] [LC 98. Validate Binary Search Tree](https://leetcode.com/problems/validate-binary-search-tree/)
- [ ] [LC 230. Kth Smallest Element in a BST](https://leetcode.com/problems/kth-smallest-element-in-a-bst/)
- [ ] [LC 235. Lowest Common Ancestor of a Binary Search Tree](https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-search-tree/)
- [ ] [LC 173. Binary Search Tree Iterator](https://leetcode.com/problems/binary-search-tree-iterator/)
- [ ] [LC 99. Recover Binary Search Tree](https://leetcode.com/problems/recover-binary-search-tree/)
- [ ] [CSES 1163. Traffic Lights](https://cses.fi/problemset/task/1163)
- [ ] [CF 675D. Tree Construction](https://codeforces.com/problemset/problem/675/D)
- [ ] [DM Binary Search Tree Test](https://dmoj.ca/problem/ds4)

## 3. Red-Black tree

Module `red_black`. Các judge không chấm riêng cách cân bằng, nên đây là bài cần ordered map với `O(log n)`. Hãy dùng `RedBlackTree` thay cho `BTreeMap`.

- [ ] [CF 4C. Registration System](https://codeforces.com/problemset/problem/4/C)
- [ ] [LC 1382. Balance a Binary Search Tree](https://leetcode.com/problems/balance-a-binary-search-tree/)
- [ ] [LC 729. My Calendar I](https://leetcode.com/problems/my-calendar-i/)
- [ ] [LC 981. Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/)
- [ ] [LC 220. Contains Duplicate III](https://leetcode.com/problems/contains-duplicate-iii/)
- [ ] [LC 352. Data Stream as Disjoint Intervals](https://leetcode.com/problems/data-stream-as-disjoint-intervals/)
- [ ] [CSES 1144. Salary Queries](https://cses.fi/problemset/task/1144)

## 4. B-tree và B+ tree

Module `btree` và `bplus_tree`. Không có bài nào trên bốn judge buộc phải dùng B-tree. Các bài dưới đây luyện ordered map, leaf link và range query.

- [ ] [LC 706. Design HashMap](https://leetcode.com/problems/design-hashmap/)
- [ ] [LC 938. Range Sum of BST](https://leetcode.com/problems/range-sum-of-bst/)
- [ ] [LC 116. Populating Next Right Pointers in Each Node](https://leetcode.com/problems/populating-next-right-pointers-in-each-node/)
- [ ] [LC 2034. Stock Price Fluctuation](https://leetcode.com/problems/stock-price-fluctuation/)
- [ ] [LC 731. My Calendar II](https://leetcode.com/problems/my-calendar-ii/)
- [ ] [CF 52C. Circular RMQ](https://codeforces.com/problemset/problem/52/C)

## 5. LSM tree

Module `lsm`. Không có bài trực tiếp. Các bài dưới đây luyện từng thành phần: version, snapshot và k-way merge.

- [ ] [LC 21. Merge Two Sorted Lists](https://leetcode.com/problems/merge-two-sorted-lists/)
- [ ] [LC 1146. Snapshot Array](https://leetcode.com/problems/snapshot-array/)
- [ ] [LC 981. Time Based Key-Value Store](https://leetcode.com/problems/time-based-key-value-store/)
- [ ] [LC 23. Merge k Sorted Lists](https://leetcode.com/problems/merge-k-sorted-lists/)

## 6. Segment tree

Module `segment_tree`. Nhiều bài cần tự viết `Monoid` hoặc lazy riêng.

- [ ] [CSES 1646. Static Range Sum Queries](https://cses.fi/problemset/task/1646)
- [ ] [CSES 1647. Static Range Minimum Queries](https://cses.fi/problemset/task/1647)
- [ ] [CSES 1648. Dynamic Range Sum Queries](https://cses.fi/problemset/task/1648)
- [ ] [CSES 1649. Dynamic Range Minimum Queries](https://cses.fi/problemset/task/1649)
- [ ] [CSES 1650. Range Xor Queries](https://cses.fi/problemset/task/1650)
- [ ] [CSES 1651. Range Update Queries](https://cses.fi/problemset/task/1651)
- [ ] [LC 307. Range Sum Query - Mutable](https://leetcode.com/problems/range-sum-query-mutable/)
- [ ] [CF 339D. Xenia and Bit Operations](https://codeforces.com/problemset/problem/339/D)
- [ ] [CSES 1143. Hotel Queries](https://cses.fi/problemset/task/1143)
- [ ] [CSES 1749. List Removals](https://cses.fi/problemset/task/1749)
- [ ] [CSES 1190. Subarray Sum Queries](https://cses.fi/problemset/task/1190)
- [ ] [CSES 1137. Subtree Queries](https://cses.fi/problemset/task/1137)
- [ ] [CSES 1138. Path Queries](https://cses.fi/problemset/task/1138)
- [ ] [DM Segment Tree Practice 1](https://dmoj.ca/problem/stp1)
- [ ] [DM Binary Indexed Tree Test](https://dmoj.ca/problem/ds1)
- [ ] [DM Segment Tree Test](https://dmoj.ca/problem/ds3)
- [ ] [DM A Segment Tree Game](https://dmoj.ca/problem/segmentgame)
- [ ] [LC 699. Falling Squares](https://leetcode.com/problems/falling-squares/)
- [ ] [LC 715. Range Module](https://leetcode.com/problems/range-module/)
- [ ] [LC 732. My Calendar III](https://leetcode.com/problems/my-calendar-iii/)
- [ ] [LC 315. Count of Smaller Numbers After Self](https://leetcode.com/problems/count-of-smaller-numbers-after-self/)
- [ ] [LC 2407. Longest Increasing Subsequence II](https://leetcode.com/problems/longest-increasing-subsequence-ii/)
- [ ] [CF 380C. Sereja and Brackets](https://codeforces.com/problemset/problem/380/C)
- [ ] [CF 61E. Enemy is weak](https://codeforces.com/problemset/problem/61/E)
- [ ] [CF 438D. The Child and Sequence](https://codeforces.com/problemset/problem/438/D)
- [ ] [CF 242E. XOR on Segment](https://codeforces.com/problemset/problem/242/E)
- [ ] [CF 920F. SUM and REPLACE](https://codeforces.com/problemset/problem/920/F)
- [ ] [CSES 1735. Range Updates and Sums](https://cses.fi/problemset/task/1735)
- [ ] [CSES 1736. Polynomial Queries](https://cses.fi/problemset/task/1736)
- [ ] [DM Segment Tree Practice 3](https://dmoj.ca/problem/stp3)
- [ ] [DM Segment Tree Practice 4](https://dmoj.ca/problem/stp4)

## 7. Trie và radix tree

Module `trie`. Bài XOR cần tự viết binary trie.

- [ ] [LC 208. Implement Trie (Prefix Tree)](https://leetcode.com/problems/implement-trie-prefix-tree/)
- [ ] [LC 211. Design Add and Search Words Data Structure](https://leetcode.com/problems/design-add-and-search-words-data-structure/)
- [ ] [LC 648. Replace Words](https://leetcode.com/problems/replace-words/)
- [ ] [LC 677. Map Sum Pairs](https://leetcode.com/problems/map-sum-pairs/)
- [ ] [LC 1268. Search Suggestions System](https://leetcode.com/problems/search-suggestions-system/)
- [ ] [LC 421. Maximum XOR of Two Numbers in an Array](https://leetcode.com/problems/maximum-xor-of-two-numbers-in-an-array/)
- [ ] [CF 706D. Vasiliy's Multiset](https://codeforces.com/problemset/problem/706/D)
- [ ] [CF 455B. A Lot of Games](https://codeforces.com/problemset/problem/455/B)
- [ ] [CF 861D. Polycarp's phone book](https://codeforces.com/problemset/problem/861/D)
- [ ] [CSES 1731. Word Combinations](https://cses.fi/problemset/task/1731)
- [ ] [CSES 1655. Maximum Xor Subarray](https://cses.fi/problemset/task/1655)
- [ ] [LC 212. Word Search II](https://leetcode.com/problems/word-search-ii/)
- [ ] [LC 745. Prefix and Suffix Search](https://leetcode.com/problems/prefix-and-suffix-search/)
- [ ] [CF 282E. Sausage Maximization](https://codeforces.com/problemset/problem/282/E)

## 8. Merkle tree và tree hashing

Module `merkle`. Không có bài trực tiếp về SHA-256. Ý chính được luyện ở đây là so sánh subtree bằng hash.

- [ ] [LC 572. Subtree of Another Tree](https://leetcode.com/problems/subtree-of-another-tree/)
- [ ] [LC 652. Find Duplicate Subtrees](https://leetcode.com/problems/find-duplicate-subtrees/)
- [ ] [CSES 1700. Tree Isomorphism I](https://cses.fi/problemset/task/1700)
- [ ] [CSES 1139. Distinct Colors](https://cses.fi/problemset/task/1139)
- [ ] [LC 1948. Delete Duplicate Folders in System](https://leetcode.com/problems/delete-duplicate-folders-in-system/)

## 9. Tự luyện trên library

- [ ] Tự luyện: Thêm `floor` và `ceiling` cho `RedBlackTree`.
- [ ] Tự luyện: Đo height của `Bst` và `RedBlackTree` khi insert dãy đã sorted.
- [ ] Tự luyện: Thêm bulk load cho `BPlusTree` từ dữ liệu đã sorted.
- [ ] Tự luyện: Thêm leveled compaction cho `LsmTree`.
- [ ] Tự luyện: Viết consistency proof cho `MerkleTree` theo RFC 6962.
