#include "include/header.h"

/* display options */

bool awsum_table_mode = false;	/* false by default */
/* if true, print items in columns and then go to the next column
 * if false, print items from left to right and then go to next row(down) */

const bool config_warnings = true;	/* true by default */
/* will warn the user when the settings in the config.c file might be invalid */

const uint16_t table_width = 6;		/* 6 by default */
/* this is the width of the table (the number of words displayed on the x axis */

const uint8_t indenting = 2;	/* 2 by default */
/* this is the default indenting value 
 * (the number of lines being skipped in order to seperate different elements) */

const bool verbose = false;	/* false by default */
/* shows more logs and information about the program */


bool ignore_warn = false;	/* false by default */
/* ignores some warnings */


/* Parsing & command options */

ALL_WORD_LISTS default_word_list = en_nyt;	/* nyt by default (nyt = New York Times word list) */
/* this sets the default word list
 * it is used when no word list is specified in the command */

int command_arguments_context = 4;	/* 4 by default */
/* this is the amount of arguments displayed around the error when a user types an invalid argument
 * the value corresponds to the number of arguments displayed before the error and after the error
 * it helps to provide context to the user whenever they make a mistake */

/* this caps the amount of results that can be printed */
uint64_t element_cap = 250;			/* default is 250 */
bool cap_total_elements = false;	/* default is false */

/* Define the default filename for the custom word list */
char *custom_list_name = "default_custom_list.txt";	/* this file can be created / modified in order to parse througha custom word list */
/* TODO: compare the default word list to the actual defaut to see if it has been changed
 * if it hasn't, prompt the user for the word list name */


/* Initialise the program_name variable */
const char *program_name = "wordle-solver";	/* wordle by default */
