typedef enum  
{
	no_word_list = 0,
	en_nyt,
	en_common,
	en_all,
	fr_all,
	la_common,
	la_all,
	custom_list,
	undefined_list,
} ALL_WORD_LISTS ;

typedef enum 
{
	draw,
	xdraw,
} warnings;

typedef enum
{
	drawing_mode,
	matching_mode,
	validating_mode,
} parsing_modes;

typedef enum
{
	CMD_MISSING_ARGS = 1,
	NEGATIVE_INDEX = 3,
	INTEGER_BOUNDS = 4,
	CMD_INDEX_BOUNDS = 5,
	NO_SUCH_FILE = 6,
	FEAT_NOT_IMPLEMENTED = 7,
	CMD_INVALID_ARG = 10,
	UNKNOWN_WORD_LIST = 15,
	NO_POSSIBLE_ANSWERS = 20,
	WORD_TOO_LONG = 21,
	WORD_TOO_SHORT = 22,
	FORMATTING_ERROR = 31,
	BUFFER_WRITE_FAIL = 32,
	MALLOC_FAIL = 33,
	FILENAME_FAIL = 50,
	FILEPATH_FAIL = 51,
	INPUT_FAIL = 52,
	INVALID_INDEX = 55,
	INVALID_LETTER = 56,
	INVALID_WORD = 60,
	VERBOSE_FAIL = 61,
	ZERO_SIZED_BUF = 62,
	INVALID_CONFIG = 70,
	UNDEFINED_LIST = 71,
	MULTI_LET_SUPPORT = 80,
	NO_WORD_LIST = 72
} error_codes;

struct prs_args
{
	uint32_t *flag_r;
	ALL_WORD_LISTS w_list;
	int num_args;
	bool *first_exec;
};

enum parsing_type
{
	undefined = 0,
	strict,
	exclude,
	include,
	absent
};

struct data_for_parsing
{
	enum parsing_type type;
	int index;
	char character;
};

typedef struct
{
	struct data_for_parsing *search_data;
	size_t num_entries;
	ALL_WORD_LISTS list;
	uint32_t current_read;
} command_data;
