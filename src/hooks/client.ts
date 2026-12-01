import { Client, Collection, GatewayIntentBits, Partials } from "discord.js";

let client: Client;
let commands: Collection<string, any> = new Collection();

export const useClient = () => {
        if (!client) {
                client = new Client({
                        intents: [
                                GatewayIntentBits.Guilds
                        ],
                        partials: [Partials.GuildMember, Partials.Channel]
                });
        }
        return client;
};

export const useCommands = () => {
        if (!commands) commands = new Collection();
        return commands;
};