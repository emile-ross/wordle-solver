# wordle cheat

This is a wordle solver engine

It finds all words matching your criterias (see [examples](#example-commands))

## Download and compile
Supported on :
[![Linux](https://img.shields.io/badge/Linux-FCC624?logo=linux&logoColor=black)](#)
[![macOS](https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=F0F0F0)](#)
[![Windows](https://custom-icon-badges.demolab.com/badge/Windows-0078D6?logo=windows11&logoColor=white)](#)


### Download for Arch Linux via AUR 

```sh
yay -S wordle-solver-git
```

or alternatively

```sh
git clone https://aur.archlinux.org/wordle-solver-git.git
cd wordle-solver-git/
makepkg -si
cd ..
```

### Download & compile (all distros)

Anyone can also compile the program from source by cloning this repo and compiling using the makefile

```sh
git clone https://github.com/emile-ross/wordle-solver
cd wordle-solver/
make wordle
sudo make install # either sudo or doas
cd ..
```

## Usage

[Skip to examples](#example-commands)

The wordle engine accepts 4 different flags:

## Wordle solving

### ``--strict``

Use this flag if letter is at the correct position.  (the letter is green)  
Specify the letter and it's position.  

``-s [LETTER] [POSITION]``

### ``--exclude``

Use this flag if the letter is not in the word at (x) position.  (the letter is yellow)
The flag can be used to tell the program the letter isn't at a specific position.  Use it to specify you got a yellow letter at (x) position.  

``-x [LETTER] [POSITION]``

### ``--includes``

Use this flag if the letter is in the word somewhere.  (the letter is yellow)

``-i [LETTER]``

### ``--absent``

Use this flag if the letter is not in the word.  (the letter is grey)

``-a [LETTER]``

## example commands:

### simple command
the following command will search for all words (in the nyt word list) with the following characteristics:
- first letter is A (-s A 1)
- second letter is D (-s D 2)
```sh
wordle-solver -s A 1 -s D 2
```

### complex command
This command searches for all words following these characteristics:
- first letter is A (-s A 1)
- the letter D is somewhere in the word (-i D)
- there isn't the letter D at the third position (-x D 3)
- the letter Z is not in this word (-a Z)

```sh
wordle-solver -s A 1 -i D -x D 3 -a Z
```

## real scenario

Lets say you typed "K I T T Y" as your first guess for the wordle.  If the K in KITTY is green and the Y is yellow, the answer can be narrowed down to a single word.


Since K was green and it was the first letter, you can use the flag ``-s K 1`` 
You can use the ``-i`` & ``-x`` flags because Y was yellow.  The flag ``-i Y`` combined with ``-x Y 5`` narrows down the answer to all words with a Y but no Y as the last letter.  

Full command: ``wordle-solver -s K 1 -i Y -x Y 5``

Command output: 

<img src="assets/showcase.png" alt="KAYAK 1 possible words" width=450>

## Word validation

### ``--validate``
The ``-v`` flag can be used in order to check if a word exists.  

The ``-v`` flag takes in the word to lookup directly from the command

example command:
```sh
wordle-solver -v share
```
This command would check if the word "share" can be found in any word list. 

The program will then display a message for each word list it can be found in.  

There is no limit to the amount of flags one can use.


## word lists
This program includes several word lists:

You can use a custom word list with the ``-w custom`` flag

Make sure your word list is sorted in alphabetical order before using it

### all words

The ``all_words`` list includes a list of [all english words](https://raw.githubusercontent.com/emile-ross/wordle-solver/refs/heads/main/lists/en_all_words.txt) including some that may be valid only in certain parts of the world.  
The ``-w all`` flag specifies the ``all_words`` list.  

### common words
The ``common_words`` list is a list of the most [common 5 letter words](https://raw.githubusercontent.com/emile-ross/wordle-solver/refs/heads/main/lists/en_com_words.txt).  It is shorter than the ``all_words`` list while being longer than the ``nyt_words`` list.  
The ``-w common`` flag specifies the ``common_words`` list.  

### New York Times words

The ``nyt_words`` list is a list of all possible [New York Times answers](https://raw.githubusercontent.com/emile-ross/wordle-solver/refs/heads/main/lists/en_nyt_words.txt).  
This the default word list the program will use whenever you don't specify a word list.  
The ``-w nyt`` flag specifies the ``nyt_words`` list.  

### all french words

The ``fr_all_words`` list is a list of [all 5 letter french words](https://raw.githubusercontent.com/emile-ross/wordle-solver/refs/heads/main/lists/fr_all_words.txt).  The ``-w fr`` flag specifies the french word list.  

### all latin words

This list is composed of [all 5 letter latin words](https://raw.githubusercontent.com/emile-ross/wordle-solver/refs/heads/main/lists/la_all_words.txt).

The ``-w la`` or ``-w latin`` flags specify the latin word list


### common latin words

This list is composed of [common 5 letter latin words](https://raw.githubusercontent.com/emile-ross/wordle-solver/refs/heads/main/lists/la_com_words.txt).

The ``-w la-com`` or ``-w latin-common`` flags specify the latin word list

# contributors

<!-- from zerfithel/pongc -->
<img src="https://avatars.githubusercontent.com/u/153707128?v=4"
    alt="emile-ross's avatar"
    width="50"
    height="50"
    style="border-radius:10%;"> <img src="https://avatars.githubusercontent.com/u/224387542?v=4"
    alt="zerfithel's avatar"
    width="50"
    height="50"
    style="border-radius:10%;">
