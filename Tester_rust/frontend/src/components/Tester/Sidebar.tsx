import React, { useEffect, useState } from "react";
import { TesterSidebarClasses } from "./Tester";
import { useGlobalStore } from "../../global";
import { Action_f, Application_f, ChildApplicationInfo, Response, Sequence_f } from "../../models/application";
import { TesterApi } from "./Api";
import { invoke } from "@tauri-apps/api/core";

export const Sidebar = () => {

  useEffect(() => {
      const fetchApplication = async () => {
          try {
              const visited = new Set<string>();
              let pendingIds = ["0"];
  
              const allApplications = new Map<string, Application_f>();
              const allActions = new Map<string, Action_f>();
              const allSequences = new Map<string, Sequence_f>();
  
            while (pendingIds.length > 0) {
                  pendingIds = [...new Set(pendingIds)].filter(id => !visited.has(id));
  
                  if (pendingIds.length === 0) break;
  
                  pendingIds.forEach(id => visited.add(id));
  
                  const res = await invoke<Response<any[]>>("get_applications", {
                      appIds: pendingIds
                  });                
  
                  if (!res.success) {
                      console.error(res.error);
                      return;
                  }
              
                  console.log(res) 
  
                  const applications = res.data as {
                      app: Application_f;
                      actions: Action_f[];
                      sequences: Sequence_f[];
                      children: ChildApplicationInfo[];
                  }[];
  
                  const nextIds: string[] = [];
  
                  for (const item of applications) {
                      const application = item.app;
  
                      item.actions.forEach(action => allActions.set(action.Id, action));
                      item.sequences.forEach(sequence => allSequences.set(sequence.Id, sequence));
  
                      item.children.forEach(child => {
                          if (!visited.has(child.Id)) {
                              nextIds.push(child.Id);
                          }
                      });
  
                      allApplications.set(application.AppId, {
                          ...application,
                          Actions: item.actions.map(action => action.Id),
                          Sequences: item.sequences.map(sequence => sequence.Id),
                          Children: item.children.map(child => child.Id)
                      });
                  }
  
                  pendingIds = nextIds;
              }
  
              // Publish everything to Zustand after fetching is complete.
              const store = useGlobalStore.getState();
  
              allActions.forEach((action, id) => store.setActions(id, action));
              allSequences.forEach((sequence, id) => store.setSequences(id, sequence));
              allApplications.forEach((application, id) => store.setApplications(id, application));
  
              store.setCurrentApplicationId(allApplications.get("0")?.AppId ?? null);
              
  
              const updatedStore = useGlobalStore.getState();
              
              console.log("Applications:", updatedStore.Applications);
              console.log("Actions:", updatedStore.Actions);
              console.log("Sequences:", updatedStore.Sequences);
  
          } catch (error) {
              console.error("Failed to initialize applications:", error);
          }
      };
  
      fetchApplication();
  }, []);
  
  return (
    <div className={TesterSidebarClasses.container}>
      <SidebarButtonsController />

      <Sidebar_gloablApp_headeing />

      <Sidebar_list />
    </div>
  );
};

const SidebarButtonsController = () => {
  ///////////////////////////////////////////////////////////////////////////////////////////////
  let [showActions, setActionShow] = useState(false);

  const setApplications = useGlobalStore((state) => state.setApplications);
  const setActions = useGlobalStore((state) => state.setActions);
  const setSequences = useGlobalStore((state) => state.setSequences);

  let handleCreateAction = () => {
    setActionShow((prev) => !prev);
  };

  let handleCreateApplication = async () => {
    let parent_app_id = useGlobalStore.getState().CurrentApplicationId;

    if (parent_app_id === null) {
      console.error("Parent Application ID is null");
      return;
    }

    let res = await TesterApi.Application.CreateApplication(parent_app_id);

    if (!res.success) {
      console.error(res.error);
      return;
    }

    if (res.data === null) {
      console.error("Application data is null");
      return;
    }

    let new_application = res.data;

    const parent_app = useGlobalStore
      .getState()
      .Applications.get(parent_app_id);

    if (!parent_app) {
      console.error("Parent Application not found");
      return;
    }

    // Save new application
    setApplications(new_application.AppId, new_application);

    // Add child ID to parent application
    setApplications(parent_app_id, {
      ...parent_app,
      Children: [...parent_app.Children, new_application.AppId],
    });
  };

  let handleCreateSequence = async () => {
    let current_app_id = useGlobalStore.getState().CurrentApplicationId;

    if (current_app_id === null) {
      console.error("Current Application ID is null");
      return;
    }

    let res = await TesterApi.Sequence.CreateSequence(current_app_id);

    if (!res.success) {
      console.error(res.error);
      return;
    }

    if (res.data === null) {
      console.error("Sequence data is null");
      return;
    }

    let new_sequence = res.data;

    const current_app = useGlobalStore
      .getState()
      .Applications.get(current_app_id);

    if (!current_app) {
      console.error("Current Application not found");
      return;
    }

    // Save sequence
    setSequences(new_sequence.Id, new_sequence);

    // Add sequence ID to application
    setApplications(current_app_id, {
      ...current_app,
      Sequences: [...current_app.Sequences, new_sequence.Id],
    });
  };

  let handleCreateHttp = async () => {
    let current_app_id = useGlobalStore.getState().CurrentApplicationId;

    if (current_app_id === null) {
      console.error("Current Application ID is null");
      return;
    }

    let res = await TesterApi.HttpAction.CreateHttpAction(current_app_id);

    if (!res.success) {
      console.error(res.error);
      return;
    }

    if (res.data === null) {
      console.error("HTTP Action data is null");
      return;
    }

    let new_action: Action_f = {
      Id: res.data,
      Name: "New_Action",
      Type: "http",
    };

    const current_app = useGlobalStore
      .getState()
      .Applications.get(current_app_id);

    if (!current_app) {
      console.error("Current Application not found");
      return;
    }

    // Save action
    setActions(new_action.Id, new_action);

    // Add action ID to application
    setApplications(current_app_id, {
      ...current_app,
      Actions: [...current_app.Actions, new_action.Id],
    });

    setActionShow(false);
  };

  let handleCreateWs = async () => {
    let current_app_id = useGlobalStore.getState().CurrentApplicationId;

    if (current_app_id === null) {
      console.error("Current Application ID is null");
      return;
    }

    let res = await TesterApi.WsAction.CreateWsAction(current_app_id);

    if (!res.success) {
      console.error(res.error);
      return;
    }

    if (res.data === null) {
      console.error("WebSocket Action data is null");
      return;
    }

    let new_action: Action_f = {
      Id: res.data,
      Name: "New_Action",
      Type: "ws",
    };

    const current_app = useGlobalStore
      .getState()
      .Applications.get(current_app_id);

    if (!current_app) {
      console.error("Current Application not found");
      return;
    }

    // Save action
    setActions(new_action.Id, new_action);

    // Add action ID to application
    setApplications(current_app_id, {
      ...current_app,
      Actions: [...current_app.Actions, new_action.Id],
    });

    setActionShow(false);
  };
  ///////////////////////////////////////////////////////////////////////////////////////////////

  return (
    <div className={TesterSidebarClasses.buttonsContainer}>
      <div className={TesterSidebarClasses.applicationButton}>
        <button onClick={handleCreateApplication}>Create Application</button>

        {/*{showApplications && (
                <>
                    <div className={TesterSidebarClasses.buttonModaloverlay} onClick={() => setApplicationShow(false)} />
                    <div className="applcation-modal">
                        <button>Child Application</button>
                    </div>
                </>
            )} */}
      </div>

      <div className="action-button">
        <button onClick={handleCreateAction}>Create Action</button>

        {showActions && (
          <>
            <div
              className={TesterSidebarClasses.buttonModaloverlay}
              onClick={() => setActionShow(false)}
            />
            <div className="action-modal">
              <button onClick={handleCreateHttp}>HTTP Action</button>
              <button onClick={handleCreateWs}>WebSocket Action</button>
            </div>
          </>
        )}
      </div>

      <div className={TesterSidebarClasses.sequenceButton}>
        <button onClick={handleCreateSequence}>Create Sequence</button>

        {/* {showSequences && (
                <>
                    <div className={TesterSidebarClasses.buttonModaloverlay} onClick={() => setSequenceShow(false)} />
                    <div className="sequence-modal">
                        <button>Create Sequence</button>
                    </div>
                </>
            )} */}
      </div>
    </div>
  );
};

const Sidebar_gloablApp_headeing = () => {
  const setCurrentApplicationId = useGlobalStore(
    (state) => state.setCurrentApplicationId,
  );

  const handleClick = () => {
    const GlobalApplication = useGlobalStore
      .getState()
      .Applications.get("0");

    setCurrentApplicationId(GlobalApplication?.AppId ?? null);
  };

  return (
    <div onClick={handleClick}>
      GLOBAL
    </div>
  );
};

let ListTemplateClasses = {
  container: "sidebar-list-container",
  item: "sidebar-list-item",
  icon: "sidebarlisticon",
};
const Sidebar_list = () => {
  const GlobalApplication = useGlobalStore(
    (state) => state.Applications.get("0") ?? null,
  );
  return (
    <>
      {GlobalApplication ? (
        <SidebarTemplate
          application={GlobalApplication}
          classes={ListTemplateClasses}
        />
      ) : (
        <></>
      )}
    </>
  );
};

interface SidebarTemplateProps {
  application: Application_f;
  classes: any;
}
const SidebarTemplate = React.memo(({ application, classes }: SidebarTemplateProps) => {
    const setCurrentApplicationId = useGlobalStore(
      (state) => state.setCurrentApplicationId,
    );

    const setcurretnappid = () => {
      // console.log("new current id is ",application.AppId)
      setCurrentApplicationId(application.AppId);
    };

    const store = useGlobalStore.getState();

    return (
      <div className={classes.container}>
        {application.Children.map((childId) => {
          const child = store.Applications.get(childId);

          if (!child) return null;

          return (
            <SidebarApplicationTemplate key={child.AppId} application={child} />
          );
        })}

        {application.Actions.map((actionId) => {
          const action = store.Actions.get(actionId);

          if (!action) return null;

          return (
            <SidebarActionTemplate
              key={action.Id}
              action={action}
              updatecurrentappid={setcurretnappid}
            />
          );
        })}

        {application.Sequences.map((sequenceId) => {
          const sequence = store.Sequences.get(sequenceId);

          if (!sequence) return null;

          return (
            <SidebarSequenceTemplate
              key={sequence.Id}
              sequence={sequence}
              updatecurrentappid={setcurretnappid}
            />
          );
        })}
      </div>
    );
  },
);

interface SidebarActionTemplateProps {
  action: Action_f;
  updatecurrentappid: () => void;
}

interface SidebarSequenceTemplateProps {
  sequence: Sequence_f;
  updatecurrentappid: () => void;
}

interface SidebarApplicationTemplateProps {
  application: Application_f;
}

const SidebarActionTemplate = React.memo(
  ({ action, updatecurrentappid }: SidebarActionTemplateProps) => {
    const getCurrentApplicationId = useGlobalStore(
      (state) => state.getCurrentApplicationId,
    );
    const addToTabs = useGlobalStore((state) => state.addToTabs);

    const handleClick = () => {
      updatecurrentappid();

      const appId = getCurrentApplicationId();
      if (appId === null) return;
      addToTabs({
        TypeId: action.Id,
        AppId: appId,
        TabType: action.Type,
        Name: action.Name,
      });
    };

    return (
      <div className={ListTemplateClasses.item} onClick={handleClick}>
        <div className={ListTemplateClasses.icon}>
          {action.Type.toUpperCase()}
        </div>
        <p>{action.Name}</p>
      </div>
    );
  },
);

const SidebarSequenceTemplate = React.memo(
  ({ sequence, updatecurrentappid }: SidebarSequenceTemplateProps) => {
    const getCurrentApplicationId = useGlobalStore(
      (state) => state.getCurrentApplicationId,
    );
    const addToTabs = useGlobalStore((state) => state.addToTabs);

    const handleClick = () => {
      updatecurrentappid();

      const appId = getCurrentApplicationId();
      if (appId === null) return;

      addToTabs({
        TypeId: sequence.Id,
        AppId: appId,
        TabType: "sequence",
        Name: sequence.Name,
      });
    };
    return (
      <div className={ListTemplateClasses.item} onClick={handleClick}>
        <div className={ListTemplateClasses.icon}>S</div>
        <div>
          {/* <p>ID: {sequence.Id}</p> */}
          <p>Name: {sequence.Name}</p>
        </div>
      </div>
    );
  },
);

const SidebarApplicationTemplate = React.memo(
  ({ application }: SidebarApplicationTemplateProps) => {
    const [showDetails, setShowDetails] = useState<boolean>(false);

    const applicationData = useGlobalStore((state) =>
      state.Applications.get(application.AppId),
    );
    const setCurrentApplicationId = useGlobalStore(
      (state) => state.setCurrentApplicationId,
    );

    const handleClick = () => {
      if (!applicationData) return;

      setCurrentApplicationId(applicationData.AppId);
    };

    if (!applicationData) return null;

    return (
      <div>
        <div className={ListTemplateClasses.item}>
          <p onClick={handleClick}>Name: {applicationData.AppName}</p>

          <button
            type="button"
            onClick={() => {
              setShowDetails((prev) => !prev);
              setCurrentApplicationId(applicationData.AppId);
            }}
          >
            {showDetails ? "▲" : "▼"}
          </button>
        </div>

        {showDetails && (
          <SidebarTemplate
            application={applicationData}
            classes={ListTemplateClasses}
          />
        )}
      </div>
    );
  },
);
