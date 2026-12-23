import { invoke } from "@tauri-apps/api/core";
import { Application_f, Response, Sequence_f } from "../../models/application";

class Tester_Api {
  Application: Application_Api;
  Sequence: Sequence_Api;
  HttpAction: HttpAction_Api;
  WsAction: WsAction_Api;

  constructor() {
    this.Application = new Application_Api();
    this.Sequence = new Sequence_Api();
    this.HttpAction = new HttpAction_Api();
    this.WsAction = new WsAction_Api();
  }
}

class Application_Api {
  GetApplication(app_id: string) {}
  GetApplications(app_ids: string[]) {}

  async CreateApplication(parentAppId: string,): Promise<Response<Application_f>> {
    console.log("Operation: CreateApplication");

    try {
      const response = await invoke<Response<Application_f>>(
        "create_application",
        {
          appName: "New Application",
          parentAppId,
        },
      );

      return response;
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);

      return {
        success: false,
        data: null,
        error: message,
      };
    }
  }
}

class Sequence_Api {
  GetSequence(seq_id: string) {}
  GetSequences(seq_ids: string[]) {}

  async CreateSequence(appId: string,): Promise<Response<Sequence_f>> {
    console.log("Operation: CreateSequence");

    try {
      const res = await invoke<Response<Sequence_f>>("create_sequence", {
        sequenceName: "New Sequence",
        appId,
      });

      return res;
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);

      return {
        success: false,
        data: null,
        error: message,
      };
    }
  }
}

class HttpAction_Api {
  GetHttpAction(action_id: string) {}
  GetHttpActions(action_ids: string[]) {}

  async CreateHttpAction(appId: string,): Promise<Response<string>> {
    console.log("Operation: CreateHttpAction");

    try {
      const res = await invoke<Response<string>>("create_http_action", {
        actionName: "New_Action",
        actionType: "http",
        appId,
      });

      return res;
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);

      return {
        success: false,
        data: null,
        error: message,
      };
    }
  }
}

class WsAction_Api {
  GetWsAction(action_id: string) {}
  GetWsActions(action_ids: string[]) {}

  async CreateWsAction(appId: string,): Promise<Response<string>> {
    console.log("Operation: CreateWsAction");

    try {
      const res = await invoke<Response<string>>("create_ws_action", {
        actionName: "New_Action",
        actionType: "ws",
        appId,
      });

      return res;
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);

      return {
        success: false,
        data: null,
        error: message,
      };
    }
  }
}

export const TesterApi = new Tester_Api();