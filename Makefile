BINARY_FILE = wordle-solver
# printing
# found at /src/printing/*
libs_filenames := ctype compare 
LIBS := $(addprefix src/libs/, $(libs_filenames))
LIBS_FP := $(addsuffix .c, $(LIBS))

lists_filenames := name list_matching
LISTS := $(addprefix src/lists/, $(lists_filenames))
LISTS_FP := $(addsuffix .c, $(LISTS))

# printing
# found at /src/printing/*
printing_filenames := table texts verbose
PRINTING := $(addprefix src/printing/, $(printing_filenames))
PRINTING_FP := $(addsuffix .c, $(PRINTING))

# found at /src/*.c
src_filenames := command_parsing config errors file_reading globals main parsing validate match_store

# memory management
# found at /src/memory/*
mem_filenames := buffers checks
MEMORY := $(addprefix src/memory/, $(mem_filenames))
MEMORY_FP := $(addsuffix .c, $(MEMORY))


# files under src/ (directly no recursive)
FILES := $(addprefix src/, $(src_filenames))
SRC_FP := $(addsuffix .c, $(FILES)) 

ALL_FP = $(SRC_FP) $(PRINTING_FP) $(MEMORY_FP) $(LISTS_FP) $(LIBS_FP)

ALL_FLAGS = -Wall -Wextra -Wpedantic -std=c99 -Wconversion -Wshadow -Wswitch-enum
OUT = -o $(BINARY_FILE)

.PHONY: wordle
wordle:
	cargo clean
	cargo build --release -vv
	cp target/release/$(BINARY_FILE) .

# used for the base and base-e recipes
all_flags_cmd = $(CC) $(OUT) $(ALL_FLAGS)

all: base-e
base:
	$(all_flags_cmd) $(ALL_FP)  -Werror -g

android: wordle
	cp -f $(BINARY_FILE) ~
	chmod u+x ~/$(BINARY_FILE)
	@echo "The \"$(BINARY_FILE)\" file was copied to your home directory"
	@echo "execute it with ~/$(BINARY_FILE)"

clean:
	rm $(BINARY_FILE) *.o
	cargo clean
