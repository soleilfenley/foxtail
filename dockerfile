FROM node:26-slim
WORKDIR /foxtail
COPY package*.json ./
RUN npm install
COPY . .
CMD [ "npm", "run" ]
