import { SlashCommandBuilder } from "discord.js";
import { useCommands } from "./client";

export interface Command {
        data: SlashCommandBuilder;
        execute: (interaction: any) => Promise<void>;
}

export const command = (options: {
        name: string;
        description: string;
        execute: Command["execute"];
}): Command => {
        const data = new SlashCommandBuilder()
                .setName(options.name)
                .setDescription(options.description);

        const cmd: Command = { data, execute: options.execute };

        useCommands().set(cmd.data.name, cmd);

        return cmd;
};