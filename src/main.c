#include "include/header.h"


int c_main(const bool package_installed, const int argc, const char *restrict argv[])
{
	installed_package = package_installed;
	uint32_t num_possible_answers = 0;
	valid_expression = false;
	bool find_match_mode = true; /* true by default
	 * true: finds all possible words matching all criterias
	 * false: tries to make a pattern with the letter colour */

	/* rust loop check */
	for (int i = 0; i < argc; i++)
	{
		if (cmp(argv[i], "--validate", "-v"))
			exit(0);
	}

	if (argc >= 2)  /* or else there's nothing */
	{
		int flag_r = ARGS_BEFORE_FLAG_BASE;
		/* execute command parsing and provide the address of find_match_mode
		 * in order to then dereference the address */
		command_data *data = command_parsing(argc, flag_r, argv, &find_match_mode);

		if (data != NULL)
		{
			bool first_exec = true;
			struct prs_args parsing_arguments = 
			{
				&data->current_read,
				data->list,
				argc,
				&first_exec
			};

			for (size_t i = 0; i < data->num_entries - 1; i++)
			{
				if (verbose)
					printf("index is %d\n", data->search_data[i].index);
				parsing(parsing_arguments, data->search_data[i], &num_possible_answers);
			}
		}
		free(data->search_data);
		free(data);
	}
	else
	{
		err(CMD_MISSING_ARGS);
		return 1;
	}

	if (find_match_mode)
		print_as_table(table_width, num_possible_answers, awsum_table_mode, filtered_arr);

	return 0;
}
