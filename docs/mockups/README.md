# Mockups of the new version

Open [atlas-mockup.html](atlas-mockup.html) with a double click. It is a single file of 87 KB and can be sent to others. The fonts need the internet: the mockup takes them from Google Fonts.

A switch between two looks is at the bottom right. The numbers are real, for 2025 and 2026. Scrolling, country search, clicking a dot, the slider and the comparison work. Not working: the dossier, the CSV, the citation, sorting of the table, the relief of weights, the walk through Central Asia.

## Is it understandable?

Give the file to two or three people who have not seen the site. Explain nothing. Ask the questions one by one and take the time.

| Question | Right answer | Where it is |
|---|---|---|
| Which country is first? | United States | first screen |
| What is the rank of Kenya? | 66th | search on the first screen |
| Which region is the weakest on average? | Pacific, 27 | second hall |
| Where is Uzbekistan weakest? | Resilience, 80th | country page |
| Where do the numbers come from? | Oxford Insights, 2026 | caption under every chart |

It is good if each question takes less than 30 seconds. Write down where people stopped or asked "what is this?". That matters more than whether they like it.

## How it is made

- `build_data.py` collects the numbers from the tables of the project, `mockup.js` draws, `bundle.py` puts everything into one file.
- This code does not go into the site. With a processor slowed down four times the dots still move in jerks; the real version has to solve that.
