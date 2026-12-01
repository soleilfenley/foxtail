import { command } from "../../hooks/commands"

export default command({
        name: "ping",
        description: 'Replies with, "Pong!"',
        async execute(interaction) {
                await interaction.reply(
                        `Pong! Thanks for checking, ${interaction.user.username}!`
                )
        }
})