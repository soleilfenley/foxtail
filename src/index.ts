import "./env";
import "./commands";
import { useClient, useCommands } from "./hooks";
import { REST, Routes } from "discord.js";

const token = `${process.env.BOT_TOKEN}`;
const clientId = `${process.env.BOT_ID}`;
const guildId = `${process.env.GUILD_ID}`;

useClient().once("clientReady", async () => {
        const commands = useCommands().map((command) => command.data.toJSON());
        const rest = new REST({ version: "10" }).setToken(token);
        
        try {
                console.log(`Registering ${commands.length} commands...`);
                await rest.put(
                        Routes.applicationGuildCommands(clientId, guildId),
                        { body: commands }
                );
                console.log(`Successfully registered ${commands.length} commands.`);
        } catch (error) {
                console.error(error);
        }
});

useClient().on("interactionCreate", async (interaction) => {
        if (!interaction.isChatInputCommand()) return;

        const command = useCommands().get(interaction.commandName);
        if (!command) {
                console.error(`No command matching ${interaction.commandName} was found.`);
                return;
        }

        try {
                await command.execute(interaction);
        } catch (error) {
                console.error(error);
                await interaction.reply({
                        content: "There was an error while executing this command!",
                        ephemeral: true
                });
        }
});

useClient().login(token)