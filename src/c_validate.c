#include "include/header.h"

/* this is fully sitting unused as of version 1.6.1 
 * released on 2026-12-28 */
void validate_word(char *command_word_string)
{
	bool word_matches = false;
	bool word_list_matches[NUM_WORD_LISTS + 1];

	/* loop one more time with <= in order to set the next 
	 * bool to false (avoids uninitialised condition) */
	for (int i = 0; i <= NUM_WORD_LISTS; i++)
	{
		word_list_matches[i] = false;
	}

	if (command_word_string == NULL)
	{
		/* word is NULL therefore it can't be used */
		err(INVALID_WORD);
		exit(EXIT_FAILURE);
	}

	for (uint32_t i = en_nyt; i != custom_list; i++)
	{
		int o = 0;
		uint32_t num_words = 0;
		char (*ptr)[INDEX_LETTERS_WORD] = list_match((ALL_WORD_LISTS)i, &num_words, true);
	
		uint32_t lb = 0;
		uint32_t ub = num_words - 1;

		uint32_t mid = (uint32_t)middle(0, (int)num_words - 1);
		int ret = strcmp(command_word_string, ptr[mid]);
		if (!ret)
		{
			word_list_matches[i] = true;
			word_matches = true;
		}
		else
		{
			while (lb <= ub && o < 1024)
			{
				mid = (uint32_t)middle(lb, ub);

				if (mid >= num_words)
				{
					fprintf(stderr, "Invalid index to word (out of bounds)\n");
					fprintf(stderr, "lower bound: %d\nupper bound: %d\nindex: %d\n", lb, ub, mid);
					exit(EXIT_FAILURE);
				}

				ret = strcmp(command_word_string, ptr[mid]);
				o++;

				if (ret < 0)
				{
					ub = mid - 1;
				}
				else if (ret > 0)
				{
					lb = mid + 1;
				}
				else 
				{
					break;
				}
			}

			if (ret == 0)
			{
				word_list_matches[i] = true;
				word_matches = true;
			}

			if (o >= 1024)
			{
				fprintf(stderr, "Failed checking after %d operations\n", o);
			}
		}
		free(ptr);
	}

	if (word_matches)
	{
		printf(ANSI_GREEN"was found in the following lists: \n\n");

		/* print matching word lists */
		for (uint16_t i = 0; i < NUM_WORD_LISTS; i++)
		{
			if (word_list_matches[i])
			{
				printf("%s \n", word_list_name((ALL_WORD_LISTS)i, NULL));

				if (i == fr_all)
				{
					uint16_t next = i + 1;
					if (word_list_matches[next] || word_list_matches[next+1])
						printf("\n");
				}
			}
		}
		printf(STYLE_END);
	}
	else
	{
		printf("The word \"%s\" was "BOLD_S"not found"STYLE_END" in any word list\n", command_word_string);
	}
}

uint64_t middle(int64_t lb, int64_t ub)
{
	if (ub > INT32MAX)
	{
		fprintf(stderr, "%ld is outside the integer range (from %d to %d)\n", ub, (0-INT32MAX-1), INT32MAX);
	}

	int64_t dif = ub - lb;
	if (dif == 0)
	{
		return (unsigned)lb;
	}
	else if (dif < 0)
	{
		fprintf(stderr, "Invalid bounds, lower bound \"%ld\" lb is greater than upper bound \"%ld\"\n", lb, ub);
		exit(EXIT_FAILURE);
	}
	return (unsigned)(lb + (dif / 2));
}
