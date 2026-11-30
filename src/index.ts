import "./env"

const { Client, Events, GatewayIntentBits } = require('discord.js');
const token = `${process.env.BOT_TOKEN}`;

const client = new Client({ intents: [GatewayIntentBits.Guilds] });

client.login(token);