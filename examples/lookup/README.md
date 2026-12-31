# Find pupils by number

Run `jaba wachalawa` from this folder with the v0.7 development compiler. The project uses only fictional data. The [program](src/main.jaba) and [expected output](expected.txt) are shared by native and WebAssembly tests.

1. Start with an empty dictionary from numbers to pupils. Store a pupil with a zero mark at number 10 and a pupil with no marks at number 2.
2. Replace the marks at number 10. The keys come back in numeric order, so number 2 prints first. Each entry shows the number, name and count of marks.
3. Look up number 10 in the earlier snapshot. Its first mark is still zero. Remove number 10 from a new snapshot. The next lookup takes the missing branch.
4. Insert the two current names into a text set. Add حسن again. Iterating the set prints two names, each once. Text ordering follows UTF-8 bytes.

Try changing number 2's name to مريم. The dictionary will still have two pupils. The explicit insertion of حسن will still give the set two names. Remove that insertion to see a set containing just مريم.

The main [register](../roster/README.md) uses an array to keep enrolment order for tied marks. Updates in this example copy an ordered tree. Measure the cost before using this version for a large class.
